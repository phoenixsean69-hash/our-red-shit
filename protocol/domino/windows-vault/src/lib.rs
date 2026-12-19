#![cfg(windows)]
#![deny(unsafe_op_in_unsafe_fn)]

use ed25519_dalek::SigningKey;
use rand_core::{OsRng, RngCore};
use zeroize::{Zeroize, Zeroizing};

use std::io;
use std::ptr::{null, null_mut};
use std::slice;

use windows_sys::Win32::Foundation::LocalFree;

use windows_sys::Win32::Security::Cryptography::{
    CryptProtectData,
    CryptUnprotectData,
    CRYPT_INTEGER_BLOB,
    CRYPTPROTECT_UI_FORBIDDEN,
};

const MAX_BLOB_BYTES: usize = 65536;
const DOMAIN: &[u8] = b"RED_SHIFT_DOMINO_VAULT_V1\0";

#[derive(Debug)]
pub enum VaultError {
    InvalidContext,
    InvalidSize,
    InvalidOutput,
    RandomnessUnavailable,
    PublicKeyMismatch,
    Windows(io::Error),
}

type Outcome<T> = Result<T, VaultError>;

fn context_bytes(
    context: &str,
    public_key: &[u8; 32],
) -> Outcome<Vec<u8>> {
    if context.is_empty()
        || context.len() > 256
        || !context.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || b == b'_'
                || b == b'-'
                || b == b':'
        })
    {
        return Err(VaultError::InvalidContext);
    }

    let mut output = DOMAIN.to_vec();

    output.extend_from_slice(
        &(context.len() as u32).to_be_bytes()
    );

    output.extend_from_slice(context.as_bytes());
    output.extend_from_slice(public_key);

    Ok(output)
}

fn input_blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr().cast_mut(),
    }
}

// Owns the buffer allocated by Windows.
// Clears its contents before releasing the allocation.

struct NativeBuffer {
    blob: CRYPT_INTEGER_BLOB,
}

impl NativeBuffer {
    fn new() -> Self {
        Self {
            blob: CRYPT_INTEGER_BLOB {
                cbData: 0,
                pbData: null_mut(),
            },
        }
    }

    fn bytes(&self) -> Outcome<&[u8]> {
        let size = self.blob.cbData as usize;

        if self.blob.pbData.is_null()
            || size == 0
            || size > MAX_BLOB_BYTES
        {
            return Err(VaultError::InvalidOutput);
        }

        // SAFETY:
        // DPAPI returned an allocated buffer with
        // its associated length. This object owns it.

        Ok(unsafe {
            slice::from_raw_parts(
                self.blob.pbData,
                size,
            )
        })
    }
}

impl Drop for NativeBuffer {
    fn drop(&mut self) {
        if !self.blob.pbData.is_null() {
            unsafe {
                if self.blob.cbData > 0 {
                    let memory =
                        slice::from_raw_parts_mut(
                            self.blob.pbData,
                            self.blob.cbData as usize,
                        );

                    memory.zeroize();
                }

                LocalFree(self.blob.pbData.cast());
            }
        }
    }
}

/// Generate a fresh Ed25519 signing identity.
/// No seed is printed or persisted as plaintext.

pub fn generate_signing_key() -> Outcome<SigningKey> {
    let mut seed = Zeroizing::new([0u8; 32]);
    let mut rng = OsRng;

    rng.try_fill_bytes(&mut *seed)
        .map_err(|_| {
            VaultError::RandomnessUnavailable
        })?;

    Ok(SigningKey::from_bytes(&seed))
}

/// Protect a signing key with user-scoped DPAPI.
///
/// Context must identify its intended institution,
/// role and subject in production.
///
/// This is not a substitute for OS account isolation.

pub fn protect_signing_key(
    key: &SigningKey,
    context: &str,
) -> Outcome<Vec<u8>> {
    let public_key = key.verifying_key().to_bytes();

    let entropy =
        context_bytes(context, &public_key)?;

    let seed = Zeroizing::new(key.to_bytes());

    let input = input_blob(&*seed);
    let optional_entropy = input_blob(&entropy);
    let mut output = NativeBuffer::new();

    // SAFETY:
    // Input buffers remain valid throughout the call.
    // Output ownership is transferred to NativeBuffer.

    let result = unsafe {
        CryptProtectData(
            &input,
            null(),
            &optional_entropy,
            null(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output.blob,
        )
    };

    if result == 0 {
        return Err(
            VaultError::Windows(
                io::Error::last_os_error()
            )
        );
    }

    Ok(output.bytes()?.to_vec())
}

/// Restore an identity only if the expected public
/// key and intended storage context match.
///
/// The expected public key must come from trusted
/// institutional configuration.

pub fn restore_signing_key(
    protected: &[u8],
    context: &str,
    expected_public_key: &[u8; 32],
) -> Outcome<SigningKey> {
    if protected.is_empty()
        || protected.len() > MAX_BLOB_BYTES
    {
        return Err(VaultError::InvalidSize);
    }

    let entropy =
        context_bytes(context, expected_public_key)?;

    let input = input_blob(protected);
    let optional_entropy = input_blob(&entropy);
    let mut output = NativeBuffer::new();

    // SAFETY:
    // Input buffers remain valid throughout the call.
    // NativeBuffer owns and clears the returned buffer.

    let result = unsafe {
        CryptUnprotectData(
            &input,
            null_mut(),
            &optional_entropy,
            null(),
            null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output.blob,
        )
    };

    if result == 0 {
        return Err(
            VaultError::Windows(
                io::Error::last_os_error()
            )
        );
    }

    let bytes = output.bytes()?;

    if bytes.len() != 32 {
        return Err(VaultError::InvalidOutput);
    }

    let mut seed = Zeroizing::new([0u8; 32]);
    seed.copy_from_slice(bytes);

    let key = SigningKey::from_bytes(&seed);

    if key.verifying_key().to_bytes()
        != *expected_public_key
    {
        return Err(VaultError::PublicKeyMismatch);
    }

    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::Signer;

    const CONTEXT: &str =
        "DEVELOPMENT:DEVICE:DEVICE_001";

    #[test]
    fn generates_distinct_identities() {
        let first = generate_signing_key().unwrap();
        let second = generate_signing_key().unwrap();

        assert_ne!(
            first.verifying_key(),
            second.verifying_key()
        );
    }

    #[test]
    fn protects_and_restores_identity() {
        let original = generate_signing_key().unwrap();

        let public =
            original.verifying_key().to_bytes();

        let encrypted =
            protect_signing_key(
                &original, CONTEXT
            ).unwrap();

        drop(original);

        let restored = restore_signing_key(
            &encrypted,
            CONTEXT,
            &public,
        ).unwrap();

        assert_eq!(
            restored.verifying_key().to_bytes(),
            public
        );
    }

    #[test]
    fn restored_key_can_sign_valid_message() {
        let key = generate_signing_key().unwrap();

        let public =
            key.verifying_key().to_bytes();

        let encrypted =
            protect_signing_key(
                &key, CONTEXT
            ).unwrap();

        let restored = restore_signing_key(
            &encrypted,
            CONTEXT,
            &public,
        ).unwrap();

        let message = b"DOMINO_KEY_VAULT_TEST";

        let signature = restored.sign(message);

        assert!(
            key.verifying_key()
                .verify_strict(message, &signature)
                .is_ok()
        );
    }

    #[test]
    fn rejects_wrong_context() {
        let key = generate_signing_key().unwrap();

        let public =
            key.verifying_key().to_bytes();

        let encrypted =
            protect_signing_key(
                &key, CONTEXT
            ).unwrap();

        assert!(
            restore_signing_key(
                &encrypted,
                "DEVELOPMENT:LECTURER:LECTURER_001",
                &public,
            ).is_err()
        );
    }

    #[test]
    fn rejects_wrong_expected_identity() {
        let key = generate_signing_key().unwrap();
        let other = generate_signing_key().unwrap();

        let encrypted =
            protect_signing_key(
                &key, CONTEXT
            ).unwrap();

        assert!(
            restore_signing_key(
                &encrypted,
                CONTEXT,
                &other.verifying_key().to_bytes(),
            ).is_err()
        );
    }

    #[test]
    fn rejects_corrupted_blob() {
        let key = generate_signing_key().unwrap();

        let public =
            key.verifying_key().to_bytes();

        let mut encrypted =
            protect_signing_key(
                &key, CONTEXT
            ).unwrap();

        let index = encrypted.len() / 2;
        encrypted[index] ^= 0xff;

        assert!(
            restore_signing_key(
                &encrypted,
                CONTEXT,
                &public,
            ).is_err()
        );
    }

    #[test]
    fn rejects_truncated_blob() {
        let key = generate_signing_key().unwrap();

        let public =
            key.verifying_key().to_bytes();

        let mut encrypted =
            protect_signing_key(
                &key, CONTEXT
            ).unwrap();

        encrypted.truncate(8);

        assert!(
            restore_signing_key(
                &encrypted,
                CONTEXT,
                &public,
            ).is_err()
        );
    }

    #[test]
    fn rejects_empty_blob() {
        assert!(matches!(
            restore_signing_key(
                &[],
                CONTEXT,
                &[0u8; 32]
            ),
            Err(VaultError::InvalidSize)
        ));
    }

    #[test]
    fn rejects_oversized_blob() {
        let oversized =
            vec![0u8; MAX_BLOB_BYTES + 1];

        assert!(matches!(
            restore_signing_key(
                &oversized,
                CONTEXT,
                &[0u8; 32]
            ),
            Err(VaultError::InvalidSize)
        ));
    }

    #[test]
    fn rejects_invalid_storage_context() {
        let key = generate_signing_key().unwrap();

        assert!(matches!(
            protect_signing_key(&key, "../INVALID"),
            Err(VaultError::InvalidContext)
        ));
    }
}