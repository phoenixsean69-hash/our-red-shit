use crate::{package::{random, valid_id, Result},receipt::{Kind,Receipt}};
use ed25519_dalek::VerifyingKey;
use std::{collections::{BTreeMap,BTreeSet},time::{Duration,Instant}};
#[derive(Clone,Copy,PartialEq,Eq)] enum Phase { Collecting, Preparing, Committed }
struct Device { candidate:String,key:VerifyingKey,challenge:[u8;32],challenge_at:Instant,seq:u64,ready:Option<Instant>,prepared:Option<Instant> }
pub(crate) struct Barrier { session:String, package:[u8;32], epoch:u64, phase:Phase, roster:BTreeMap<String,Device>, authority:VerifyingKey, ttl:Duration }
// Non-cloneable authorization capability; only a successful commit constructs it.
pub(crate) struct Commitment { session:String, package:[u8;32], epoch:u64, authority:VerifyingKey }
impl Commitment { pub(crate) fn binding(&self)->(&str,[u8;32],u64,&VerifyingKey){(&self.session,self.package,self.epoch,&self.authority)} }
impl Barrier {
 pub(crate) fn new(session:&str,package:[u8;32],authority:VerifyingKey,roster:Vec<(String,String,VerifyingKey)>,ttl:Duration)->Result<Self>{
  if !valid_id(session)||roster.is_empty()||roster.len()>1000||ttl.is_zero()||authority.is_weak(){return Err("bad session configuration");}
  let mut devices=BTreeMap::new();let mut candidates=BTreeSet::new();let mut keys=BTreeSet::new();
  for(id,candidate,key)in roster{if !valid_id(&id)||!valid_id(&candidate)||key.is_weak()||key==authority||devices.contains_key(&id)||!candidates.insert(candidate.clone())||!keys.insert(key.to_bytes()){return Err("invalid or duplicate roster identity");}devices.insert(id,Device{candidate,key,challenge:random()?,challenge_at:Instant::now(),seq:0,ready:None,prepared:None});}
  Ok(Self{session:session.into(),package,epoch:1,phase:Phase::Collecting,roster:devices,authority,ttl})
 }
 pub(crate) fn challenge(&self,device:&str)->Result<([u8;32],u64,Kind)>{let d=self.roster.get(device).ok_or("unknown device")?;let k=match self.phase{Phase::Collecting=>Kind::Ready,Phase::Preparing=>Kind::Prepared,Phase::Committed=>return Err("already committed")};Ok((d.challenge,self.epoch,k))}
 fn fresh(t:Option<Instant>,now:Instant,ttl:Duration)->bool{t.and_then(|i|now.checked_duration_since(i)).is_some_and(|age|age<=ttl)}
 pub(crate) fn accept(&mut self,r:&Receipt)->Result<()> {
  let now=Instant::now();if r.session!=self.session||r.package!=self.package||r.epoch!=self.epoch{return Err("wrong session/package/epoch");}
  let kind=match self.phase{Phase::Collecting=>Kind::Ready,Phase::Preparing=>Kind::Prepared,Phase::Committed=>return Err("already committed")};
  let d=self.roster.get_mut(&r.device).ok_or("unknown device")?;
  if r.candidate!=d.candidate||r.kind!=kind||r.challenge!=d.challenge||!Self::fresh(Some(d.challenge_at),now,self.ttl)||r.seq<=d.seq{return Err("wrong identity, challenge, phase or replay");}
  r.check(&d.key)?;
  if kind==Kind::Prepared&&!Self::fresh(d.ready,now,self.ttl){return Err("readiness expired");}
  // Rotate each consumed challenge, so a signed message cannot refresh readiness.
  let next=random()?;d.challenge=next;d.challenge_at=now;d.seq=r.seq;
  match kind{Kind::Ready=>d.ready=Some(now),Kind::Prepared=>d.prepared=Some(now)};Ok(())
 }
 pub(crate) fn counts(&self)->(usize,usize,usize){let now=Instant::now();let ready=self.roster.values().filter(|d|Self::fresh(d.ready,now,self.ttl)).count();let prep=self.roster.values().filter(|d|Self::fresh(d.ready,now,self.ttl)&&Self::fresh(d.prepared,now,self.ttl)).count();(self.roster.len(),ready,prep)}
 pub(crate) fn prepare(&mut self)->Result<()> {let(n,r,_)=self.counts();if self.phase!=Phase::Collecting||r!=n{return Err("readiness incomplete");}let next:Vec<[u8;32]>=(0..n).map(|_|random()).collect::<Result<_>>()?;for(d,c)in self.roster.values_mut().zip(next){d.challenge=c;d.challenge_at=Instant::now();}self.phase=Phase::Preparing;Ok(())}
 pub(crate) fn reset(&mut self)->Result<()> {if self.phase==Phase::Committed{return Err("already committed");}let epoch=self.epoch.checked_add(1).ok_or("epoch exhausted")?;let next:Vec<[u8;32]>=(0..self.roster.len()).map(|_|random()).collect::<Result<_>>()?;for(d,c)in self.roster.values_mut().zip(next){d.challenge=c;d.challenge_at=Instant::now();d.seq=0;d.ready=None;d.prepared=None;}self.epoch=epoch;self.phase=Phase::Collecting;Ok(())}
 // The caller must already be a session-authorized native controller.
 // No persistence or actual key release occurs here.
 pub(crate) fn commit(&mut self)->Result<Commitment>{let(n,r,p)=self.counts();if self.phase!=Phase::Preparing||r!=n||p!=n{return Err("collective preparation incomplete");}self.phase=Phase::Committed;Ok(Commitment{session:self.session.clone(),package:self.package,epoch:self.epoch,authority:self.authority.clone()})}
}
#[cfg(test)] pub(crate) mod tests{use super::*;use ed25519_dalek::SigningKey;
 pub(crate) fn key(i:u32)->SigningKey{let mut seed=[0;32];seed[..4].copy_from_slice(&i.to_be_bytes());SigningKey::from_bytes(&seed)}
 pub(crate) fn setup(n:u32,package:[u8;32])->Barrier{Barrier::new("SESSION",package,key(0).verifying_key(),(1..=n).map(|i|(format!("D{i}"),format!("C{i}"),key(i).verifying_key())).collect(),Duration::from_secs(300)).unwrap()}
 pub(crate) fn signed(b:&Barrier,i:u32,seq:u64)->Receipt{let(challenge,epoch,kind)=b.challenge(&format!("D{i}")).unwrap();let mut r=Receipt{session:b.session.clone(),package:b.package,device:format!("D{i}"),candidate:format!("C{i}"),epoch,challenge,seq,kind,sig:[0;64]};r.sign(&key(i)).unwrap();r}
 #[test] fn all_200_signed_receipts_required(){let mut b=setup(200,[5;32]);for i in 1..200{b.accept(&signed(&b,i,1)).unwrap();}assert!(b.prepare().is_err());b.accept(&signed(&b,200,1)).unwrap();b.prepare().unwrap();for i in 1..200{b.accept(&signed(&b,i,2)).unwrap();}assert!(b.commit().is_err());b.accept(&signed(&b,200,2)).unwrap();assert!(b.commit().is_ok());assert!(b.commit().is_err());}
 #[test] fn rejects_forgery_and_replay(){let mut b=setup(2,[5;32]);let mut r=signed(&b,1,1);r.sign(&key(2)).unwrap();assert!(b.accept(&r).is_err());let good=signed(&b,1,1);b.accept(&good).unwrap();assert!(b.accept(&good).is_err());assert_eq!(b.counts(),(2,1,0));}
 #[test] fn invalidates_old_epoch(){let mut b=setup(1,[5;32]);let r=signed(&b,1,1);b.reset().unwrap();assert!(b.accept(&r).is_err());assert_eq!(b.counts(),(1,0,0));}
 #[test] fn expiry_blocks_release(){let mut b=setup(1,[5;32]);b.accept(&signed(&b,1,1)).unwrap();b.prepare().unwrap();b.accept(&signed(&b,1,2)).unwrap();b.roster.get_mut("D1").unwrap().ready=Instant::now().checked_sub(Duration::from_secs(301));assert!(b.commit().is_err());}
 #[test] fn rejects_duplicate_public_identity(){assert!(Barrier::new("SESSION",[5;32],key(0).verifying_key(),vec![("D1".into(),"C1".into(),key(1).verifying_key()),("D2".into(),"C2".into(),key(1).verifying_key())],Duration::from_secs(60)).is_err());}
}
