use crate::{barrier::Commitment,package::{hash,put,verify,Result,Sealed,Secret}};
use ed25519_dalek::{SigningKey,Signer,VerifyingKey};
use zeroize::Zeroizing;
// In-memory reference object; never log, serialize in plaintext to disk,
// or send over an unauthenticated/unencrypted transport.
pub(crate) struct Release {session:String, package:[u8;32],epoch:u64,key:Zeroizing<[u8;32]>,sig:[u8;64]}
impl Release {
 fn bytes(&self)->Zeroizing<Vec<u8>>{let mut v=Zeroizing::new(b"DOMINO-RELEASE-V1\0".to_vec());put(&mut v,&self.session);v.extend_from_slice(&self.package);v.extend_from_slice(&self.epoch.to_be_bytes());v.extend_from_slice(&hash(&*self.key));v}
 pub(crate) fn issue(commit:Commitment,p:&Sealed,secret:Secret,signer:&SigningKey)->Result<Self>{let(session,package,epoch,authority)=commit.binding();if &signer.verifying_key()!=authority||p.session!=session||p.digest()?!=package{return Err("release binding mismatch");}p.open(session,authority,secret.bytes())?;let mut r=Self{session:session.into(),package,epoch,key:Zeroizing::new(*secret.bytes()),sig:[0;64]};r.sig=signer.sign(&r.bytes()).to_bytes();Ok(r)}
 pub(crate) fn open(&self,p:&Sealed,expected_session:&str,expected_epoch:u64,authority:&VerifyingKey)->Result<Zeroizing<Vec<u8>>>{if self.session!=expected_session||self.epoch!=expected_epoch||self.package!=p.digest()?{return Err("release does not match session");}verify(authority,&self.bytes(),&self.sig)?;p.open(expected_session,authority,&self.key)}
}
#[cfg(test)] mod tests{use super::*;use crate::{barrier::tests::{key,setup,signed},package::seal};
 fn ready(p:&Sealed)->Commitment{let mut b=setup(2,p.digest().unwrap());for i in 1..=2{b.accept(&signed(&b,i,1)).unwrap();}b.prepare().unwrap();for i in 1..=2{b.accept(&signed(&b,i,2)).unwrap();}b.commit().unwrap()}
 #[test] fn full_release_roundtrip(){let(p,k)=seal("SESSION",b"questions",&key(0)).unwrap();let r=Release::issue(ready(&p),&p,k,&key(0)).unwrap();assert_eq!(&r.open(&p,"SESSION",1,&key(0).verifying_key()).unwrap()[..],b"questions");}
 #[test] fn cannot_commit_early(){let(p,_)=seal("SESSION",b"questions",&key(0)).unwrap();let mut b=setup(2,p.digest().unwrap());assert!(b.commit().is_err());}
 #[test] fn rejects_wrong_authority(){let(p,k)=seal("SESSION",b"questions",&key(0)).unwrap();assert!(Release::issue(ready(&p),&p,k,&key(1)).is_err());}
 #[test] fn rejects_other_package_and_epoch(){let(p,k)=seal("SESSION",b"questions",&key(0)).unwrap();let(q,_)=seal("SESSION",b"other",&key(0)).unwrap();let r=Release::issue(ready(&p),&p,k,&key(0)).unwrap();assert!(r.open(&q,"SESSION",1,&key(0).verifying_key()).is_err());assert!(r.open(&p,"SESSION",2,&key(0).verifying_key()).is_err());}
 #[test] fn rejects_modified_release(){let(p,k)=seal("SESSION",b"questions",&key(0)).unwrap();let mut r=Release::issue(ready(&p),&p,k,&key(0)).unwrap();r.key[0]^=1;assert!(r.open(&p,"SESSION",1,&key(0).verifying_key()).is_err());}
}
