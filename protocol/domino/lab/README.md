# DOMINO protocol laboratory (D03-D09)

Executable reference components only, not production approval.
The Tauri application does not expose these modules.
All listeners in tests bind loopback only. No WLAN changes.
D03: AES-GCM and signed ciphertext; no final .rsexam wire decoder.
D04: bounded untrusted UDP advertisement; not real LAN discovery.
D05: bounded TCP frame with expected digest; no TLS or production retry service.
D06: signed readiness messages and existing institution trust checks.
D07: logical relay scheduler; no real multi-hop transfers.
D08: immutable roster of pre-authorized public keys, monotonic receipt and
challenge freshness, two barriers; no protected OS integration or durable commit.
D09: in-memory signed release bound to one successful commitment, session,
epoch and package; no on-wire release delivery or synchronized clocks.
Production requires trusted roster provisioning, revocation, authenticated
transport, persistent authority state, service isolation, final package parser,
UI integration, real Wi-Fi trials and fault/recovery/security review.
Never use deterministic test keys for actual exams.
