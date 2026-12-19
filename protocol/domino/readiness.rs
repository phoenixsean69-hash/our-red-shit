use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Collecting,
    Preparing,
    Committed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReceiptKind {
    Ready,
    Prepared,
}

#[derive(Debug, Clone)]
struct Receipt {
    session_id: String,
    package_hash: [u8; 32],
    candidate_id: String,
    device_id: String,
    epoch: u64,
    sequence: u64,
    kind: ReceiptKind,
}

#[derive(Debug)]
struct DeviceState {
    candidate_id: String,
    last_sequence: u64,
    ready_at: Option<u64>,
    prepared_at: Option<u64>,
}

struct Barrier {
    session_id: String,
    package_hash: [u8; 32],
    epoch: u64,
    phase: Phase,
    ttl: u64,
    devices: HashMap<String, DeviceState>,
}

type Outcome<T> = Result<T, &'static str>;

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || b == b'-'
                || b == b'_'
        })
}

impl Barrier {
    fn new(
        session_id: &str,
        package_hash: [u8; 32],
        roster: Vec<(String, String)>,
        ttl: u64,
    ) -> Outcome<Self> {
        if !valid_id(session_id) {
            return Err("Invalid session identity");
        }

        if roster.is_empty() {
            return Err("Empty examination roster");
        }

        if ttl == 0 {
            return Err("Invalid freshness window");
        }

        let mut devices = HashMap::new();
        let mut candidates = HashSet::new();

        for (device_id, candidate_id) in roster {
            if !valid_id(&device_id)
                || !valid_id(&candidate_id)
            {
                return Err("Invalid roster identity");
            }

            if devices.contains_key(&device_id) {
                return Err("Duplicate device identity");
            }

            if !candidates.insert(candidate_id.clone()) {
                return Err("Duplicate candidate identity");
            }

            devices.insert(
                device_id,
                DeviceState {
                    candidate_id,
                    last_sequence: 0,
                    ready_at: None,
                    prepared_at: None,
                },
            );
        }

        Ok(Self {
            session_id: session_id.to_owned(),
            package_hash,
            epoch: 1,
            phase: Phase::Collecting,
            ttl,
            devices,
        })
    }

    fn fresh(
        timestamp: Option<u64>,
        now: u64,
        ttl: u64,
    ) -> bool {
        timestamp
            .and_then(|at| now.checked_sub(at))
            .is_some_and(|age| age <= ttl)
    }

    fn ready_count(&self, now: u64) -> usize {
        self.devices.values().filter(|device| {
            Self::fresh(device.ready_at, now, self.ttl)
        }).count()
    }

    fn prepared_count(&self, now: u64) -> usize {
        self.devices.values().filter(|device| {
            Self::fresh(device.ready_at, now, self.ttl)
                && Self::fresh(
                    device.prepared_at,
                    now,
                    self.ttl,
                )
        }).count()
    }

    fn all_ready(&self, now: u64) -> bool {
        !self.devices.is_empty()
            && self.ready_count(now) == self.devices.len()
    }

    fn all_prepared(&self, now: u64) -> bool {
        !self.devices.is_empty()
            && self.prepared_count(now)
                == self.devices.len()
    }

    // MODEL BOUNDARY:
    // The future native trust layer must authenticate
    // the receipt before calling this operation.
    //
    // `now` must come from the trusted authority's
    // monotonic clock, never from the remote device.

    fn accept_authenticated_receipt(
        &mut self,
        receipt: Receipt,
        now: u64,
    ) -> Outcome<()> {
        if self.phase == Phase::Committed {
            return Err("Release already committed");
        }

        if receipt.session_id != self.session_id {
            return Err("Session mismatch");
        }

        if receipt.package_hash != self.package_hash {
            return Err("Package hash mismatch");
        }

        if receipt.epoch != self.epoch {
            return Err("Stale preparation epoch");
        }

        let device = self.devices
            .get_mut(&receipt.device_id)
            .ok_or("Unregistered device")?;

        if receipt.candidate_id != device.candidate_id {
            return Err("Candidate-device mismatch");
        }

        if receipt.sequence <= device.last_sequence {
            return Err("Duplicate or replayed receipt");
        }

        match receipt.kind {
            ReceiptKind::Ready => {
                if self.phase != Phase::Collecting {
                    return Err("Not collecting readiness");
                }

                device.ready_at = Some(now);
            }

            ReceiptKind::Prepared => {
                if self.phase != Phase::Preparing {
                    return Err("Preparation not authorized");
                }

                if !Self::fresh(
                    device.ready_at,
                    now,
                    self.ttl,
                ) {
                    return Err("Readiness expired");
                }

                device.prepared_at = Some(now);
            }
        }

        device.last_sequence = receipt.sequence;

        Ok(())
    }

    fn begin_preparation(&mut self, now: u64)
        -> Outcome<()>
    {
        if self.phase != Phase::Collecting {
            return Err("Invalid preparation transition");
        }

        if !self.all_ready(now) {
            return Err("Collective readiness incomplete");
        }

        self.phase = Phase::Preparing;

        Ok(())
    }

    // This commits only the reference model's state.
    // It does not release a cryptographic key.
    //
    // Production must additionally verify lecturer
    // authority and durably persist the commitment.

    fn commit_release(&mut self, now: u64)
        -> Outcome<()>
    {
        if self.phase != Phase::Preparing {
            return Err("Release not permitted in this phase");
        }

        if !self.all_ready(now) {
            return Err("Collective readiness incomplete");
        }

        if !self.all_prepared(now) {
            return Err("Collective preparation incomplete");
        }

        self.phase = Phase::Committed;

        Ok(())
    }

    fn reset_preparation(&mut self) -> Outcome<()> {
        if self.phase == Phase::Committed {
            return Err("Committed release cannot be reset");
        }

        self.epoch = self.epoch
            .checked_add(1)
            .ok_or("Preparation epoch exhausted")?;

        for device in self.devices.values_mut() {
            device.last_sequence = 0;
            device.ready_at = None;
            device.prepared_at = None;
        }

        self.phase = Phase::Collecting;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: [u8; 32] = [7; 32];

    fn roster(count: usize) -> Vec<(String, String)> {
        (1..=count).map(|i| {
            (
                format!("DEVICE_{i}"),
                format!("CANDIDATE_{i}"),
            )
        }).collect()
    }

    fn barrier(count: usize) -> Barrier {
        Barrier::new(
            "SESSION_001",
            HASH,
            roster(count),
            60,
        ).unwrap()
    }

    fn receipt(
        b: &Barrier,
        index: usize,
        kind: ReceiptKind,
        sequence: u64,
    ) -> Receipt {
        Receipt {
            session_id: b.session_id.clone(),
            package_hash: b.package_hash,
            candidate_id: format!("CANDIDATE_{index}"),
            device_id: format!("DEVICE_{index}"),
            epoch: b.epoch,
            sequence,
            kind,
        }
    }

    fn ready(
        b: &mut Barrier,
        index: usize,
        now: u64,
    ) {
        let message =
            receipt(b, index, ReceiptKind::Ready, 1);

        b.accept_authenticated_receipt(message, now)
            .unwrap();
    }

    fn prepared(
        b: &mut Barrier,
        index: usize,
        now: u64,
    ) {
        let message =
            receipt(b, index, ReceiptKind::Prepared, 2);

        b.accept_authenticated_receipt(message, now)
            .unwrap();
    }

    #[test]
    fn rejects_empty_roster() {
        assert!(
            Barrier::new(
                "SESSION_001",
                HASH,
                vec![],
                60
            ).is_err()
        );
    }

    #[test]
    fn rejects_duplicate_devices() {
        let mut entries = roster(2);
        entries[1].0 = entries[0].0.clone();

        assert!(
            Barrier::new(
                "SESSION_001",
                HASH,
                entries,
                60
            ).is_err()
        );
    }

    #[test]
    fn rejects_duplicate_candidates() {
        let mut entries = roster(2);
        entries[1].1 = entries[0].1.clone();

        assert!(
            Barrier::new(
                "SESSION_001",
                HASH,
                entries,
                60
            ).is_err()
        );
    }

    #[test]
    fn rejects_invalid_freshness_window() {
        assert!(
            Barrier::new(
                "SESSION_001",
                HASH,
                roster(1),
                0
            ).is_err()
        );
    }

    #[test]
    fn rejects_unknown_device() {
        let mut b = barrier(1);

        let message =
            receipt(&b, 99, ReceiptKind::Ready, 1);

        assert_eq!(
            b.accept_authenticated_receipt(message, 1),
            Err("Unregistered device")
        );
    }

    #[test]
    fn rejects_wrong_candidate() {
        let mut b = barrier(1);

        let mut message =
            receipt(&b, 1, ReceiptKind::Ready, 1);

        message.candidate_id = "OTHER_CANDIDATE".into();

        assert_eq!(
            b.accept_authenticated_receipt(message, 1),
            Err("Candidate-device mismatch")
        );
    }

    #[test]
    fn rejects_wrong_session() {
        let mut b = barrier(1);

        let mut message =
            receipt(&b, 1, ReceiptKind::Ready, 1);

        message.session_id = "OLD_SESSION".into();

        assert_eq!(
            b.accept_authenticated_receipt(message, 1),
            Err("Session mismatch")
        );
    }

    #[test]
    fn rejects_wrong_package() {
        let mut b = barrier(1);

        let mut message =
            receipt(&b, 1, ReceiptKind::Ready, 1);

        message.package_hash = [8; 32];

        assert_eq!(
            b.accept_authenticated_receipt(message, 1),
            Err("Package hash mismatch")
        );
    }

    #[test]
    fn duplicate_receipt_never_increases_count() {
        let mut b = barrier(2);

        let message =
            receipt(&b, 1, ReceiptKind::Ready, 1);

        b.accept_authenticated_receipt(
            message.clone(), 1
        ).unwrap();

        assert!(
            b.accept_authenticated_receipt(
                message, 2
            ).is_err()
        );

        assert_eq!(b.ready_count(2), 1);
    }

    #[test]
    fn refuses_199_of_200_ready() {
        let mut b = barrier(200);

        for i in 1..200 {
            ready(&mut b, i, 1);
        }

        assert_eq!(b.ready_count(1), 199);

        assert_eq!(
            b.begin_preparation(1),
            Err("Collective readiness incomplete")
        );

        assert_eq!(b.phase, Phase::Collecting);
    }

    #[test]
    fn refuses_199_of_200_prepared() {
        let mut b = barrier(200);

        for i in 1..=200 {
            ready(&mut b, i, 1);
        }

        b.begin_preparation(2).unwrap();

        for i in 1..200 {
            prepared(&mut b, i, 3);
        }

        assert_eq!(b.prepared_count(3), 199);

        assert_eq!(
            b.commit_release(3),
            Err("Collective preparation incomplete")
        );
    }

    #[test]
    fn accepts_all_200_ready_and_prepared() {
        let mut b = barrier(200);

        for i in 1..=200 {
            ready(&mut b, i, 1);
        }

        b.begin_preparation(2).unwrap();

        for i in 1..=200 {
            prepared(&mut b, i, 3);
        }

        b.commit_release(4).unwrap();

        assert_eq!(b.phase, Phase::Committed);
    }

    #[test]
    fn rejects_expired_readiness() {
        let mut b = barrier(1);

        ready(&mut b, 1, 1);

        assert_eq!(b.ready_count(62), 0);

        assert!(
            b.begin_preparation(62).is_err()
        );
    }

    #[test]
    fn rejects_expired_commitment_conditions() {
        let mut b = barrier(1);

        ready(&mut b, 1, 1);
        b.begin_preparation(2).unwrap();
        prepared(&mut b, 1, 3);

        assert!(b.commit_release(62).is_err());
    }

    #[test]
    fn rejects_preparation_before_authorization() {
        let mut b = barrier(1);

        let message = receipt(
            &b, 1, ReceiptKind::Prepared, 1
        );

        assert!(
            b.accept_authenticated_receipt(
                message, 1
            ).is_err()
        );
    }

    #[test]
    fn reset_invalidates_old_receipts() {
        let mut b = barrier(1);

        let old =
            receipt(&b, 1, ReceiptKind::Ready, 1);

        b.accept_authenticated_receipt(
            old.clone(), 1
        ).unwrap();

        b.begin_preparation(2).unwrap();

        b.reset_preparation().unwrap();

        assert_eq!(b.ready_count(3), 0);
        assert_eq!(b.phase, Phase::Collecting);

        assert_eq!(
            b.accept_authenticated_receipt(old, 3),
            Err("Stale preparation epoch")
        );
    }

    #[test]
    fn permits_recovery_with_new_epoch() {
        let mut b = barrier(1);

        ready(&mut b, 1, 1);
        b.begin_preparation(2).unwrap();

        b.reset_preparation().unwrap();

        ready(&mut b, 1, 3);
        b.begin_preparation(4).unwrap();
        prepared(&mut b, 1, 5);

        b.commit_release(6).unwrap();

        assert_eq!(b.phase, Phase::Committed);
    }

    #[test]
    fn prohibits_double_release_and_reset() {
        let mut b = barrier(1);

        ready(&mut b, 1, 1);
        b.begin_preparation(2).unwrap();
        prepared(&mut b, 1, 3);
        b.commit_release(4).unwrap();

        assert!(b.commit_release(5).is_err());
        assert!(b.reset_preparation().is_err());
    }
}