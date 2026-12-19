use std::collections::BTreeSet;
// Scheduler only: network capacity is not implied by this model.
pub(crate) fn plan(verified:&BTreeSet<u32>, pending:&BTreeSet<u32>, unavailable:&BTreeSet<u32>,fanout:usize)->Vec<(u32,u32)>{let mut waiting=pending.difference(verified).filter(|p|!unavailable.contains(p));let mut jobs=Vec::new();for s in verified.difference(unavailable){for _ in 0..fanout.min(8){if let Some(d)=waiting.next(){jobs.push((*s,*d));}else{return jobs;}}}jobs}
#[cfg(test)] mod tests{use super::*;
 #[test] fn completes_200_logical_clients(){let mut verified=BTreeSet::from([0]);let pending=(1..=200).collect();let mut rounds=0;while verified.len()<201{let jobs=plan(&verified,&pending,&BTreeSet::new(),2);assert!(!jobs.is_empty());for(s,d)in jobs{assert!(verified.contains(&s));verified.insert(d);}rounds+=1;assert!(rounds<=6);}assert_eq!(rounds,5);}
 #[test] fn unavailable_relay_is_not_selected(){let jobs=plan(&BTreeSet::from([0,1]),&BTreeSet::from([2,3]),&BTreeSet::from([1]),2);assert_eq!(jobs,vec![(0,2),(0,3)]);}
 #[test] fn no_duplicate_recipients(){let jobs=plan(&BTreeSet::from([0,1]),&BTreeSet::from([1,2,3]),&BTreeSet::new(),2);assert_eq!(jobs,vec![(0,2),(0,3)]);}
 #[test] fn no_sources_no_progress(){assert!(plan(&BTreeSet::from([0]),&BTreeSet::from([1]),&BTreeSet::from([0]),2).is_empty());}
}
