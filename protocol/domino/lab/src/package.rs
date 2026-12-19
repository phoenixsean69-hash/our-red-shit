use aes_gcm::{Aes256Gcm, Nonce, aead::{Aead, KeyInit, Payload}};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub(crate) type Result<T> = std::result::Result<T, &'static str>;
pub(crate) const MAX: usize = 1024 * 1024;
pub(crate) fn hash(data: &[u8]) -> [u8; 32] { Sha256::digest(data).into() }
pub(crate) fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N]; OsRng.try_fill_bytes(&mut bytes).map_err(|_| "randomness unavailable")?; Ok(bytes)
}
pub(crate) fn valid_id(s: &str) -> bool { !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') }
pub(crate) fn put(v: &mut Vec<u8>, s: &str) { v.extend_from_slice(&(s.len() as u32).to_be_bytes()); v.extend_from_slice(s.as_bytes()); }
pub(crate) fn verify(key: &VerifyingKey, msg: &[u8], sig: &[u8; 64]) -> Result<()> {
    if key.is_weak() { return Err("weak key"); }
    key.verify_strict(msg, &Signature::from_bytes(sig)).map_err(|_| "invalid signature")
}
#[derive(Clone)]
pub(crate) struct Sealed { pub session: String, pub nonce: [u8;12], pub ciphertext: Vec<u8>, pub signature: [u8;64] }
pub(crate) struct Secret(Zeroizing<[u8;32]>);
impl Secret { pub(crate) fn bytes(&self) -> &[u8;32] { &self.0 } }
fn aad(session: &str) -> Vec<u8> { let mut v = b"DOMINO-AEAD-V1\0".to_vec(); put(&mut v, session); v }
impl Sealed {
    fn message(&self) -> Result<Vec<u8>> {
        if !valid_id(&self.session) || self.ciphertext.len() < 17 || self.ciphertext.len() > MAX+16 { return Err("invalid sealed package"); }
        let mut v = b"DOMINO-PACKAGE-V1\0".to_vec(); put(&mut v, &self.session); v.extend_from_slice(&self.nonce); v.extend_from_slice(&hash(&self.ciphertext)); Ok(v)
    }
    pub(crate) fn wire(&self) -> Result<Vec<u8>> { let mut v=self.message()?; v.extend_from_slice(&self.signature); v.extend_from_slice(&self.ciphertext); Ok(v) }
    pub(crate) fn digest(&self) -> Result<[u8;32]> { Ok(hash(&self.wire()?)) }
    pub(crate) fn authenticate(&self, session: &str, key: &VerifyingKey) -> Result<()> { if self.session != session { return Err("wrong session"); } verify(key, &self.message()?, &self.signature) }
    pub(crate) fn open(&self, session: &str, authority: &VerifyingKey, key: &[u8;32]) -> Result<Zeroizing<Vec<u8>>> {
        self.authenticate(session, authority)?;
        let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| "bad key")?;
        let plain = cipher.decrypt(Nonce::from_slice(&self.nonce), Payload { msg: &self.ciphertext, aad: &aad(session) }).map_err(|_| "decryption failed")?;
        Ok(Zeroizing::new(plain))
    }
}
pub(crate) fn seal(session: &str, plaintext: &[u8], signer: &SigningKey) -> Result<(Sealed, Secret)> {
    if !valid_id(session) || plaintext.is_empty() || plaintext.len() > MAX { return Err("invalid package input"); }
    let key = Secret(Zeroizing::new(random()?)); let nonce = random()?;
    let cipher = Aes256Gcm::new_from_slice(key.bytes()).map_err(|_| "bad key")?;
    let ciphertext = cipher.encrypt(Nonce::from_slice(&nonce), Payload { msg: plaintext, aad: &aad(session) }).map_err(|_| "encryption failed")?;
    let mut p = Sealed { session: session.into(), nonce, ciphertext, signature: [0;64] };
    p.signature = signer.sign(&p.message()?).to_bytes(); Ok((p,key))
}
#[cfg(test)] mod tests {
    use super::*;
    fn fixture() -> (SigningKey, Sealed, Secret) { let s=SigningKey::from_bytes(&[7;32]); let (p,k)=seal("SESSION", b"confidential questions", &s).unwrap(); (s,p,k) }
    #[test] fn round_trip() { let (s,p,k)=fixture(); assert_eq!(&p.open("SESSION", &s.verifying_key(), k.bytes()).unwrap()[..], b"confidential questions"); }
    #[test] fn wrong_key() { let (s,p,_)=fixture(); assert!(p.open("SESSION", &s.verifying_key(), &[0;32]).is_err()); }
    #[test] fn wrong_signer() { let (_,p,_)=fixture(); assert!(p.authenticate("SESSION", &SigningKey::from_bytes(&[8;32]).verifying_key()).is_err()); }
    #[test] fn tampering() { let (s,mut p,k)=fixture(); p.ciphertext[0]^=1; assert!(p.open("SESSION", &s.verifying_key(), k.bytes()).is_err()); }
    #[test] fn session_binding() { let (s,p,_)=fixture(); assert!(p.authenticate("OTHER", &s.verifying_key()).is_err()); }
    #[test] fn distinct_seals() { let (_,p,k)=fixture(); let (_,q,l)=fixture(); assert_ne!(k.bytes(),l.bytes()); assert_ne!(p.nonce,q.nonce); assert_ne!(p.digest().unwrap(),q.digest().unwrap()); }
    #[test] fn bounded_inputs() { let s=SigningKey::from_bytes(&[7;32]); assert!(seal("S", &[], &s).is_err()); assert!(seal("S", &vec![1;MAX+1], &s).is_err()); }
}
