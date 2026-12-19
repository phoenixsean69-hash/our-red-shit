use crate::package::{hash, Result, MAX};
use std::io::{Read, Write};
const LIMIT: usize=MAX+512;
pub(crate) fn send(mut out: impl Write, data: &[u8]) -> Result<()> { if data.is_empty()||data.len()>LIMIT{return Err("invalid frame size");} out.write_all(&(data.len() as u32).to_be_bytes()).map_err(|_|"write header")?; out.write_all(data).map_err(|_|"write payload")?; out.flush().map_err(|_|"flush") }
pub(crate) fn receive(mut input: impl Read, expected: [u8;32]) -> Result<Vec<u8>> { let mut header=[0;4]; input.read_exact(&mut header).map_err(|_|"read header")?; let n=u32::from_be_bytes(header) as usize; if n==0||n>LIMIT{return Err("invalid frame size");} let mut data=vec![0;n];input.read_exact(&mut data).map_err(|_|"incomplete frame")?; if hash(&data)!=expected{return Err("hash mismatch");} Ok(data) }
#[cfg(test)] mod tests {
 use super::*; use std::{net::{TcpListener,TcpStream}, time::Duration};
 #[test] fn actual_tcp_loopback(){let l=TcpListener::bind("127.0.0.1:0").unwrap();let tx=TcpStream::connect_timeout(&l.local_addr().unwrap(),Duration::from_secs(3)).unwrap();let(rx,_)=l.accept().unwrap();tx.set_write_timeout(Some(Duration::from_secs(3))).unwrap();rx.set_read_timeout(Some(Duration::from_secs(3))).unwrap();let payload=vec![7;65536];let expected=hash(&payload);let t=std::thread::spawn(move||send(tx,&payload));assert_eq!(receive(rx,expected).unwrap(),vec![7;65536]);t.join().unwrap().unwrap();}
 #[test] fn rejects_oversized_header(){assert!(receive(&u32::MAX.to_be_bytes()[..],[0;32]).is_err());}
 #[test] fn rejects_corrupted(){let mut v=Vec::new();send(&mut v,b"abc").unwrap();v[4]^=1;assert!(receive(&v[..],hash(b"abc")).is_err());}
 #[test] fn rejects_interrupted(){let mut v=Vec::new();send(&mut v,b"abc").unwrap();v.pop();assert!(receive(&v[..],hash(b"abc")).is_err());}
 #[test] fn retry_from_alternate_source(){let mut good=Vec::new();send(&mut good,b"abc").unwrap();assert!(receive(&good[..5],hash(b"abc")).is_err());assert_eq!(receive(&good[..],hash(b"abc")).unwrap().as_slice(),b"abc");}
}
