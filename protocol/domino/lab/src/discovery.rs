use crate::package::{Result, valid_id};
const MAGIC: &[u8] = b"DOMINO-DISCOVERY-V1\0";
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Advertisement { pub session: String, pub package: [u8;32], pub port: u16 }
impl Advertisement {
    pub fn encode(&self) -> Result<Vec<u8>> { if !valid_id(&self.session)||self.port==0 { return Err("bad advertisement"); } let mut v=MAGIC.to_vec(); v.push(self.session.len() as u8); v.extend_from_slice(self.session.as_bytes()); v.extend_from_slice(&self.package); v.extend_from_slice(&self.port.to_be_bytes()); Ok(v) }
    pub fn decode(data: &[u8]) -> Result<Self> { let b=data.strip_prefix(MAGIC).ok_or("wrong protocol")?; let n=*b.first().ok_or("truncated")? as usize; if n==0||n>128||b.len()!=1+n+34 {return Err("bad length");} let session=std::str::from_utf8(&b[1..1+n]).map_err(|_|"bad identity")?.to_owned(); let package=b[1+n..1+n+32].try_into().map_err(|_|"bad hash")?; let port=u16::from_be_bytes(b[1+n+32..].try_into().map_err(|_|"bad port")?); let a=Self{session,package,port}; a.encode()?; Ok(a) }
}
// Discovery is an untrusted hint, never authentication.
#[cfg(test)] mod tests {
 use super::*; use std::{net::UdpSocket,time::Duration};
 fn ad()->Advertisement {Advertisement{session:"ROOM_1".into(),package:[4;32],port:5000}}
 #[test] fn actual_udp_loopback(){let rx=UdpSocket::bind("127.0.0.1:0").unwrap(); rx.set_read_timeout(Some(Duration::from_secs(3))).unwrap(); let tx=UdpSocket::bind("127.0.0.1:0").unwrap(); tx.send_to(&ad().encode().unwrap(),rx.local_addr().unwrap()).unwrap(); let mut buf=[0;512]; let(n,_)=rx.recv_from(&mut buf).unwrap(); assert_eq!(Advertisement::decode(&buf[..n]).unwrap(),ad());}
 #[test] fn rejects_trailing_bytes(){let mut v=ad().encode().unwrap(); v.push(0); assert!(Advertisement::decode(&v).is_err());}
 #[test] fn rejects_truncated(){let mut v=ad().encode().unwrap(); v.pop(); assert!(Advertisement::decode(&v).is_err());}
 #[test] fn rejects_wrong_magic(){assert!(Advertisement::decode(b"unknown").is_err());}
 #[test] fn rejects_zero_port(){let mut a=ad();a.port=0;assert!(a.encode().is_err());}
}
