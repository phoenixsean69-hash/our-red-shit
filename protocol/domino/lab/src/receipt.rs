use crate::package::{put,valid_id,verify,Result};
use domino_core::{Role, SignedCredential, TrustStore};
use ed25519_dalek::{SigningKey,Signer,VerifyingKey};
#[repr(u8)] #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub(crate) enum Kind { Ready=1, Prepared=2 }
#[derive(Clone)] pub(crate) struct Receipt {pub session:String,pub package:[u8;32],pub device:String,pub candidate:String,pub epoch:u64,pub challenge:[u8;32],pub seq:u64,pub kind:Kind,pub sig:[u8;64]}
impl Receipt {
 fn bytes(&self)->Result<Vec<u8>>{if !valid_id(&self.session)||!valid_id(&self.device)||!valid_id(&self.candidate)||self.epoch==0||self.seq==0{return Err("bad receipt identity");}let mut v=b"DOMINO-RECEIPT-V1\0".to_vec();put(&mut v,&self.session);v.extend_from_slice(&self.package);put(&mut v,&self.device);put(&mut v,&self.candidate);v.extend_from_slice(&self.epoch.to_be_bytes());v.extend_from_slice(&self.challenge);v.extend_from_slice(&self.seq.to_be_bytes());v.push(self.kind as u8);Ok(v)}
 pub(crate) fn sign(&mut self,key:&SigningKey)->Result<()>{self.sig=key.sign(&self.bytes()?).to_bytes();Ok(())}
 pub(crate) fn check(&self,key:&VerifyingKey)->Result<()>{verify(key,&self.bytes()?,&self.sig)}
 pub(crate) fn check_credential(&self, trust:&TrustStore, cert:&SignedCredential, now:u64)->Result<VerifyingKey>{if cert.claims.subject_id!=self.device{return Err("wrong credential subject");}let key=trust.verify(cert,Role::Device,now).map_err(|_|"untrusted device")?;self.check(&key)?;Ok(key)}
}
#[cfg(test)] pub(crate) mod tests {
 use super::*;use domino_core::Credential;
 pub(crate) fn sample()->Receipt{Receipt{session:"SESSION".into(),package:[1;32],device:"DEVICE".into(),candidate:"STUDENT".into(),epoch:1,challenge:[2;32],seq:1,kind:Kind::Ready,sig:[0;64]}}
 #[test] fn signed_receipt(){let k=SigningKey::from_bytes(&[3;32]);let mut r=sample();r.sign(&k).unwrap();assert!(r.check(&k.verifying_key()).is_ok());}
 #[test] fn changed_candidate(){let k=SigningKey::from_bytes(&[3;32]);let mut r=sample();r.sign(&k).unwrap();r.candidate="OTHER".into();assert!(r.check(&k.verifying_key()).is_err());}
 #[test] fn changed_challenge(){let k=SigningKey::from_bytes(&[3;32]);let mut r=sample();r.sign(&k).unwrap();r.challenge[0]^=1;assert!(r.check(&k.verifying_key()).is_err());}
 #[test] fn other_key(){let k=SigningKey::from_bytes(&[3;32]);let mut r=sample();r.sign(&k).unwrap();assert!(r.check(&SigningKey::from_bytes(&[4;32]).verifying_key()).is_err());}
 #[test] fn institution_credential_and_revocation(){let root=SigningKey::from_bytes(&[9;32]);let k=SigningKey::from_bytes(&[3;32]);let mut trust=TrustStore::new("INSTITUTION",root.verifying_key().to_bytes()).unwrap();let claims=Credential{institution_id:"INSTITUTION".into(),subject_id:"DEVICE".into(),serial:1,role:Role::Device,public_key:k.verifying_key().to_bytes(),not_before:1,not_after:100};let cert=SignedCredential{signature:root.sign(&claims.signing_bytes().unwrap()).to_bytes(),claims};let mut r=sample();r.sign(&k).unwrap();assert!(r.check_credential(&trust,&cert,50).is_ok());trust.revoke(1);assert!(r.check_credential(&trust,&cert,50).is_err());}
}
