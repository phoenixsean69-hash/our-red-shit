# DOMINO
## Red Shift Offline Distribution Protocol

Protocol version: 1
Project: Red Shift
Target deployment: 2027
Status: Engineering specification

## 1. Purpose

Distribute encrypted examination packages to authorized
computers without internet or permanent server infrastructure.

Support direct distribution and peer-assisted distribution.

The lecturer retains examination authority.
Students may relay packages but cannot authorize release.

## 2. Trust assumptions

University-managed Windows computers.
Restricted candidate operating-system accounts.
Institution-authorized lecturers and invigilators.
Protected device credentials and examination keys.

The renderer is not a trusted security boundary.
Student-supplied messages are untrusted until verified.
A signed receipt authenticates its issuer but does not
independently prove that its claims are truthful.

## 3. Supported transport architecture

Primary:
- Existing local Ethernet or Wi-Fi network.
- Lecturer-hosted wireless network, where supported.

Secondary:
- Distributed Wi-Fi Direct relay groups.
- USB transfer and recovery.

Internet connectivity is never mandatory.

Wireless adapter capabilities, client capacity,
interference and concurrent operation must be measured.

Do not assume every Windows computer can host a hotspot.

## 4. Distribution modes

DIRECT:
The lecturer distributes packages directly.

DOMINO:
Verified recipients relay identical encrypted packages
to other authorized recipients.

HYBRID:
The distribution controller chooses direct delivery
or peer assistance according to network conditions.

Relay failure must not invalidate the entire distribution.
Alternative sources must be available where possible.

## 5. Cryptography

Use AES-256-GCM for examination content encryption.
Use fresh cryptographically random content keys.
Never reuse a nonce with the same encryption key.

Use Ed25519 for institutional and device signatures.
Use SHA-256 for package and chunk identification.

Encrypt all confidential examination content, including
questions, instructions, starter files and answer material.

The usable content decryption key must not be distributed
before authorized commencement.

Session codes are discovery aids, not authentication.

Use domain-separated signed messages and a defined
unambiguous serialization format.

Do not implement custom cryptographic primitives.

## 6. Session identity

Each session binds:

- Unique session ID.
- Examination ID.
- Encrypted package hash.
- Authorized lecturer identity.
- Expected candidate and device roster.
- Roster revision.
- Preparation epoch.

A device cannot represent multiple roster entries.

IP addresses, MAC addresses and computer names are
not sufficient authentication mechanisms.

## 7. Device readiness

Expected devices must progress through:

REGISTERED
RECEIVING
RECEIVED
VERIFIED
READY
PREPARED
RELEASED
EXAMINING

READY requires:

- Complete encrypted package stored locally.
- Package signature and integrity verified.
- Candidate authorization established.
- Required system readiness checks passed.

PREPARED additionally requires:

- A current preparation challenge.
- A functioning release communication path.
- Preparation acknowledgement within the permitted window.

## 8. Readiness receipts

Every authenticated receipt binds:

- Protocol version.
- Session ID.
- Package hash.
- Candidate ID.
- Device ID.
- Roster revision.
- Preparation epoch.
- Receipt type.
- Monotonic sequence number.
- Fresh session challenge.
- Digital signature.

The authority verifies every receipt independently.

Never count duplicate devices.
Reject replayed messages and stale epochs.
Never accept a public key merely because a peer supplied it.

Use authority-controlled monotonic time for receipt expiry.
Do not trust candidate-supplied wall-clock timestamps.

## 9. Collective readiness barrier

For the current authorized roster R:

READY(R) = every member has a fresh ready receipt.

PREPARED(R) = every member has a fresh prepared receipt.

Commencement authorization requires:

- Non-empty roster.
- READY(R).
- PREPARED(R).
- Authorized lecturer.
- Valid session and package identity.
- No previous release commitment.

No percentage-based bypass is permitted.

The lecturer may not release an examination at 99.9%
readiness.

A detected failure before commitment invalidates
the affected preparation epoch.

The initial reference model conservatively invalidates
all receipts when a preparation epoch is reset.

## 10. Roster management

The roster is frozen for an active preparation epoch.

A failed device may be replaced by an authorized official.
An absent candidate may be formally excluded according
to institutional examination policy.

Record every change, reason, authorizing official and time.

A changed roster requires a new revision and preparation
epoch. Never silently reduce the expected device count.

The D01 reference model uses an immutable roster.
Authorized roster revision is a later implementation.

## 11. Release protocol

Phase 1:
Collect authenticated readiness receipts.

Phase 2:
Collect preparation acknowledgements.

Phase 3:
Commit release through the native authority.

Phase 4:
Transmit the authenticated release and decryption material.

Phase 5:
Collect release acknowledgements and measure start skew.

Never send a usable decryption key in the preparation phase.

A readiness barrier cannot guarantee perfectly simultaneous
delivery over an unreliable network.

Define a late-release recovery policy.
Record actual release delivery and examination start events.

## 12. Failure handling

Interrupted transfers:
Retry or resume through an alternative verified source.

Stale readiness:
Invalidate authorization until fresh receipts are obtained.

Lecturer failure:
Recover protected session state through an explicitly
authorized recovery authority.

Prevent conflicting release authorities.
Persist irreversible release commitments before transmission.

Student restart:
Restore durable examination state and elapsed-time evidence.

No communication failure automatically establishes cheating.

## 13. Academic integrity

Peer-to-peer services operate only during authorized
distribution and collection phases.

Disable general peer sharing during examination execution.

Enforce network and process restrictions using the managed
operating system, not merely the React interface.

Do not give students unrestricted shell or network access.

## 14. Resource protection

Enforce bounded message sizes.
Enforce bounded package and chunk sizes.
Limit concurrent transfers and connection attempts.
Reject unsupported protocol versions.
Deduplicate repeated messages.
Apply backpressure and controlled retry intervals.

Never execute received examination content.

## 15. Deployment acceptance

Test at least 200 logical candidates.
Conduct physical hardware and wireless capacity trials.
Test malformed messages and malicious relays.
Test power failures and interrupted transfers.
Test missing, duplicate, stale and forged receipts.
Test package tampering and premature access.
Measure actual commencement synchronization.
Test operation without internet.

Simulation success does not establish production readiness.

## 16. D01 implementation boundary

The readiness reference model is not production security.

It assumes receipts have already been authenticated
by a trusted native verification layer.

D01 implements the logical barrier only.

No networking.
No production cryptographic keys.
No operating-system lockdown.
No actual examination release.
No trusted device provisioning.
No durable release transaction.

These are subsequent implementation milestones.