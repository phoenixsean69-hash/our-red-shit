# Red Shift Security Requirements

## Deployment assumptions
University-managed Windows computers.
Students use restricted examination accounts.
Privileged monitoring is controlled by the institution.

## Security boundaries
Student applications must not access signing keys,
protected logs, other candidates' work or marking data.

Student-written code must run with restricted
filesystem, network and process permissions.

The renderer must not receive arbitrary shell access.

## Monitoring
Monitoring operates only during authorized exams.
Do not capture unrelated private clipboard contents,
passwords or personal files.

Security incidents require human review.
A disconnected network does not establish misconduct.

## Integrity
Use SHA-256 file hashes.
Use Ed25519 signatures.
Use hash-chained activity logs.
Detect incomplete or modified submissions.
Record monitoring failures.

Cryptographic signatures do not independently
establish that every event was captured.

## Release gates
Validate runtime isolation.
Validate application restrictions.
Validate offline installation.
Validate submission tamper detection.
Validate crash recovery.
Review permissions and content security policy.

No official examination deployment until these
security requirements have been tested.