#![forbid(unsafe_code)]

use ed25519_dalek::{Signature, VerifyingKey};
use rand_core::{OsRng, RngCore};

use std::collections::HashSet;
use std::time::{Duration, Instant};

const CREDENTIAL_DOMAIN: &[u8] =
    b"RED_SHIFT_DOMINO_CREDENTIAL_V1\0";

const CHALLENGE_DOMAIN: &[u8] =
    b"RED_SHIFT_DOMINO_CHALLENGE_V1\0";

const CHALLENGE_TTL: Duration =
    Duration::from_secs(60);

type Outcome<T> = Result<T, TrustError>;

#[derive(Debug, PartialEq, Eq)]
pub enum TrustError {
    InvalidIdentity,
    InvalidSerial,
    InvalidValidity,
    InvalidPublicKey,
    WeakPublicKey,
    RootKeyReuse,
    InstitutionMismatch,
    InvalidSignature,
    RoleMismatch,
    NotYetValid,
    Expired,
    Revoked,
    RandomnessUnavailable,
    ChallengeExpired,
    InvalidProof,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Lecturer = 1,
    Invigilator = 2,
    Device = 3,
}

#[derive(Debug, Clone)]
pub struct Credential {
    pub institution_id: String,
    pub subject_id: String,
    pub serial: u64,
    pub role: Role,
    pub public_key: [u8; 32],
    pub not_before: u64,
    pub not_after: u64,
}

#[derive(Debug, Clone)]
pub struct SignedCredential {
    pub claims: Credential,
    pub signature: [u8; 64],
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || b == b'-'
                || b == b'_'
        })
}

fn put_text(
    output: &mut Vec<u8>,
    value: &str,
) {
    output.extend_from_slice(
        &(value.len() as u32).to_be_bytes()
    );

    output.extend_from_slice(value.as_bytes());
}

fn checked_key(
    bytes: &[u8; 32],
) -> Outcome<VerifyingKey> {
    let key = VerifyingKey::from_bytes(bytes)
        .map_err(|_| TrustError::InvalidPublicKey)?;

    if key.is_weak() {
        return Err(TrustError::WeakPublicKey);
    }

    Ok(key)
}

impl Credential {
    pub fn signing_bytes(&self) -> Outcome<Vec<u8>> {
        if !valid_id(&self.institution_id)
            || !valid_id(&self.subject_id)
        {
            return Err(TrustError::InvalidIdentity);
        }

        if self.serial == 0 {
            return Err(TrustError::InvalidSerial);
        }

        if self.not_before >= self.not_after {
            return Err(TrustError::InvalidValidity);
        }

        checked_key(&self.public_key)?;

        let mut bytes = CREDENTIAL_DOMAIN.to_vec();

        put_text(&mut bytes, &self.institution_id);
        put_text(&mut bytes, &self.subject_id);

        bytes.extend_from_slice(
            &self.serial.to_be_bytes()
        );

        bytes.push(self.role as u8);

        bytes.extend_from_slice(&self.public_key);

        bytes.extend_from_slice(
            &self.not_before.to_be_bytes()
        );

        bytes.extend_from_slice(
            &self.not_after.to_be_bytes()
        );

        Ok(bytes)
    }
}

pub struct TrustStore {
    institution_id: String,
    root: VerifyingKey,
    revoked_serials: HashSet<u64>,
}

impl TrustStore {
    // Only trusted institutional configuration may
    // supply this root key. Never accept a root key
    // supplied by an untrusted remote participant.

    pub fn new(
        institution_id: &str,
        root_public_key: [u8; 32],
    ) -> Outcome<Self> {
        if !valid_id(institution_id) {
            return Err(TrustError::InvalidIdentity);
        }

        Ok(Self {
            institution_id: institution_id.into(),
            root: checked_key(&root_public_key)?,
            revoked_serials: HashSet::new(),
        })
    }

    // In production, revocation updates must be
    // authenticated and institution-authorized.

    pub fn revoke(&mut self, serial: u64) {
        self.revoked_serials.insert(serial);
    }

    // `now` is Unix time from the trusted authority.
    // It must not come from the candidate's computer.

    pub fn verify(
        &self,
        credential: &SignedCredential,
        required_role: Role,
        now: u64,
    ) -> Outcome<VerifyingKey> {
        let claims = &credential.claims;
        let message = claims.signing_bytes()?;

        if claims.institution_id != self.institution_id {
            return Err(TrustError::InstitutionMismatch);
        }

        let signature =
            Signature::from_bytes(&credential.signature);

        self.root
            .verify_strict(&message, &signature)
            .map_err(|_| TrustError::InvalidSignature)?;

        if claims.role != required_role {
            return Err(TrustError::RoleMismatch);
        }

        if now < claims.not_before {
            return Err(TrustError::NotYetValid);
        }

        if now >= claims.not_after {
            return Err(TrustError::Expired);
        }

        if self.revoked_serials.contains(&claims.serial) {
            return Err(TrustError::Revoked);
        }

        let key = checked_key(&claims.public_key)?;

        if key == self.root {
            return Err(TrustError::RootKeyReuse);
        }

        Ok(key)
    }

    pub fn issue_challenge(
        &self,
        credential: &SignedCredential,
        role: Role,
        session_id: &str,
        now: u64,
    ) -> Outcome<Challenge> {
        self.verify(credential, role, now)?;

        if !valid_id(session_id) {
            return Err(TrustError::InvalidIdentity);
        }

        let mut nonce = [0u8; 32];
        let mut rng = OsRng;

        rng.try_fill_bytes(&mut nonce)
            .map_err(|_| {
                TrustError::RandomnessUnavailable
            })?;

        let mut message = CHALLENGE_DOMAIN.to_vec();

        put_text(&mut message, session_id);

        message.extend_from_slice(
            &credential.claims.signing_bytes()?
        );

        message.extend_from_slice(&nonce);

        Ok(Challenge {
            credential: credential.clone(),
            role,
            message,
            issued: Instant::now(),
        })
    }
}

// Deliberately not Clone.
// Verification consumes this pending challenge.

pub struct Challenge {
    credential: SignedCredential,
    role: Role,
    message: Vec<u8>,
    issued: Instant,
}

impl Challenge {
    pub fn message(&self) -> &[u8] {
        &self.message
    }

    pub fn verify(
        self,
        trust: &TrustStore,
        proof: &[u8; 64],
        now: u64,
    ) -> Outcome<()> {
        if self.issued.elapsed() >= CHALLENGE_TTL {
            return Err(TrustError::ChallengeExpired);
        }

        // Recheck validity and revocation at use time.

        let key = trust.verify(
            &self.credential,
            self.role,
            now,
        )?;

        key.verify_strict(
            &self.message,
            &Signature::from_bytes(proof),
        )
        .map_err(|_| TrustError::InvalidProof)?;

        Ok(())
    }
}

// Run the existing D01 tests in the same library.

#[cfg(test)]
#[path = "readiness.rs"]
mod readiness;

#[cfg(test)]
mod tests {
    use super::*;

    use ed25519_dalek::{Signer, SigningKey};

    const NOW: u64 = 1000;

    // Deterministic testing keys only.
    // Never use these for actual examinations.

    fn root() -> SigningKey {
        SigningKey::from_bytes(&[1u8; 32])
    }

    fn device() -> SigningKey {
        SigningKey::from_bytes(&[2u8; 32])
    }

    fn fixture() -> (
        TrustStore,
        SignedCredential,
    ) {
        let root = root();

        let trust = TrustStore::new(
            "DEVELOPMENT_INSTITUTION",
            root.verifying_key().to_bytes(),
        ).unwrap();

        let claims = Credential {
            institution_id:
                "DEVELOPMENT_INSTITUTION".into(),
            subject_id: "DEVICE_001".into(),
            serial: 1,
            role: Role::Device,
            public_key:
                device().verifying_key().to_bytes(),
            not_before: 500,
            not_after: 2000,
        };

        let signature = root.sign(
            &claims.signing_bytes().unwrap()
        ).to_bytes();

        (
            trust,
            SignedCredential {
                claims,
                signature,
            },
        )
    }

    #[test]
    fn accepts_genuine_credential() {
        let (trust, cert) = fixture();

        assert!(
            trust.verify(&cert, Role::Device, NOW)
                .is_ok()
        );
    }

    #[test]
    fn rejects_unknown_root() {
        let (_, cert) = fixture();

        let other =
            SigningKey::from_bytes(&[9u8; 32]);

        let trust = TrustStore::new(
            "DEVELOPMENT_INSTITUTION",
            other.verifying_key().to_bytes(),
        ).unwrap();

        assert_eq!(
            trust.verify(&cert, Role::Device, NOW),
            Err(TrustError::InvalidSignature)
        );
    }

    #[test]
    fn rejects_wrong_institution() {
        let (trust, mut cert) = fixture();

        cert.claims.institution_id =
            "OTHER_INSTITUTION".into();

        assert_eq!(
            trust.verify(&cert, Role::Device, NOW),
            Err(TrustError::InstitutionMismatch)
        );
    }

    #[test]
    fn rejects_modified_role() {
        let (trust, mut cert) = fixture();

        cert.claims.role = Role::Lecturer;

        assert_eq!(
            trust.verify(&cert, Role::Lecturer, NOW),
            Err(TrustError::InvalidSignature)
        );
    }

    #[test]
    fn rejects_modified_public_key() {
        let (trust, mut cert) = fixture();

        let other =
            SigningKey::from_bytes(&[8u8; 32]);

        cert.claims.public_key =
            other.verifying_key().to_bytes();

        assert_eq!(
            trust.verify(&cert, Role::Device, NOW),
            Err(TrustError::InvalidSignature)
        );
    }

    #[test]
    fn rejects_expired_credential() {
        let (trust, cert) = fixture();

        assert_eq!(
            trust.verify(&cert, Role::Device, 2000),
            Err(TrustError::Expired)
        );
    }

    #[test]
    fn rejects_future_credential() {
        let (trust, cert) = fixture();

        assert_eq!(
            trust.verify(&cert, Role::Device, 499),
            Err(TrustError::NotYetValid)
        );
    }

    #[test]
    fn rejects_revoked_credential() {
        let (mut trust, cert) = fixture();

        trust.revoke(cert.claims.serial);

        assert_eq!(
            trust.verify(&cert, Role::Device, NOW),
            Err(TrustError::Revoked)
        );
    }

    #[test]
    fn device_cannot_assume_lecturer_role() {
        let (trust, cert) = fixture();

        assert_eq!(
            trust.verify(&cert, Role::Lecturer, NOW),
            Err(TrustError::RoleMismatch)
        );
    }

    #[test]
    fn rejects_invalid_identity() {
        let (trust, mut cert) = fixture();

        cert.claims.subject_id = "../INVALID".into();

        assert_eq!(
            trust.verify(&cert, Role::Device, NOW),
            Err(TrustError::InvalidIdentity)
        );
    }

    #[test]
    fn rejects_weak_root_key() {
        let mut weak = [0u8; 32];

        // Encoded identity point.
        weak[0] = 1;

        assert!(matches!(
            TrustStore::new(
                "DEVELOPMENT_INSTITUTION",
                weak
            ),
            Err(TrustError::WeakPublicKey)
        ));
    }

    #[test]
    fn accepts_correct_proof_of_possession() {
        let (trust, cert) = fixture();

        let challenge = trust.issue_challenge(
            &cert,
            Role::Device,
            "SESSION_001",
            NOW,
        ).unwrap();

        let proof = device()
            .sign(challenge.message())
            .to_bytes();

        assert!(
            challenge.verify(&trust, &proof, NOW)
                .is_ok()
        );
    }

    #[test]
    fn rejects_wrong_private_key() {
        let (trust, cert) = fixture();

        let challenge = trust.issue_challenge(
            &cert,
            Role::Device,
            "SESSION_001",
            NOW,
        ).unwrap();

        let proof = root()
            .sign(challenge.message())
            .to_bytes();

        assert_eq!(
            challenge.verify(&trust, &proof, NOW),
            Err(TrustError::InvalidProof)
        );
    }

    #[test]
    fn rejects_replayed_challenge_proof() {
        let (trust, cert) = fixture();

        let first = trust.issue_challenge(
            &cert,
            Role::Device,
            "SESSION_001",
            NOW,
        ).unwrap();

        let second = trust.issue_challenge(
            &cert,
            Role::Device,
            "SESSION_001",
            NOW,
        ).unwrap();

        let proof = device()
            .sign(first.message())
            .to_bytes();

        first.verify(&trust, &proof, NOW)
            .unwrap();

        assert_eq!(
            second.verify(&trust, &proof, NOW),
            Err(TrustError::InvalidProof)
        );
    }

    #[test]
    fn rejects_expired_challenge() {
        let (trust, cert) = fixture();

        let mut challenge = trust.issue_challenge(
            &cert,
            Role::Device,
            "SESSION_001",
            NOW,
        ).unwrap();

        let proof = device()
            .sign(challenge.message())
            .to_bytes();

        challenge.issued = Instant::now()
            .checked_sub(Duration::from_secs(120))
            .unwrap();

        assert_eq!(
            challenge.verify(&trust, &proof, NOW),
            Err(TrustError::ChallengeExpired)
        );
    }

    #[test]
    fn rejects_revocation_after_challenge_issued() {
        let (mut trust, cert) = fixture();

        let challenge = trust.issue_challenge(
            &cert,
            Role::Device,
            "SESSION_001",
            NOW,
        ).unwrap();

        let proof = device()
            .sign(challenge.message())
            .to_bytes();

        trust.revoke(cert.claims.serial);

        assert_eq!(
            challenge.verify(&trust, &proof, NOW),
            Err(TrustError::Revoked)
        );
    }
}