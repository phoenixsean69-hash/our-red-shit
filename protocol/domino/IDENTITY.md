# DOMINO Institutional Identity

Milestone: D02A

## Trust model

The institutional root public key is provisioned through
a trusted institutional channel.

The root private key must never be included in Student
Edition installations or public source repositories.

Roles:
- Lecturer
- Invigilator
- Examination device

A valid credential does not automatically authorize
every action associated with a role.

Session-specific authorization remains mandatory.

## Credential claims

Institution ID
Subject ID
Unique credential serial
Role
Ed25519 public key
Validity start
Validity end
Institutional signature

The signed message uses domain separation, fixed-width
integers and length-prefixed UTF-8 identifiers.

## Proof of possession

A credential alone is insufficient.

The authority issues a fresh 256-bit random challenge
bound to a session and credential.

The subject signs the challenge using its private key.

The authority verifies the response within 60 seconds.

Pending challenges are single-use.

## Revocation

Credentials are checked against the authority's
trusted revocation state before admission and proof
verification.

Offline revocation distribution, expiry and recovery
policy require separate implementation.

## Implementation boundary

This library does not yet provision institutional keys.

It does not provide protected Windows key storage.

It does not persist credentials or revocation records.

It does not implement network serialization.

It does not establish candidate authorization.

It does not yet feed verified receipts into D01.

No production private keys are generated.

All deterministic signing keys in tests are public
development fixtures and are unsafe for real use.