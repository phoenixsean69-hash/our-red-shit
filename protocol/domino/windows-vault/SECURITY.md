# DOMINO Windows Key Vault

Milestone: D02B

## Key generation

Use the operating system cryptographic random source.
Generate independent Ed25519 signing identities.

Never print private keys.
Never commit private keys.
Never store unencrypted private seeds.

## Key protection

Use Windows DPAPI with current-user scope.

Do not use CRYPTPROTECT_LOCAL_MACHINE scope.

Bind each protected key to its intended context
and expected public identity.

Use bounded native buffers and clear sensitive
temporary memory when releasing it.

## Production account isolation

The protected key must be owned by a separate
institution-managed Windows service identity.

Students must not have access to that account,
its protected files or its private process memory.

The React renderer must never receive key material.

The service must expose narrowly defined signing
operations with session-specific authorization.

Never provide an unrestricted signing oracle.

## Storage and recovery

Production storage requires restricted filesystem ACLs,
durable writes, protected backups and key rotation.

Institutional root keys must remain outside student
computer installations.

## Current implementation boundary

This crate implements the DPAPI protection primitive.

It does not install a Windows service.
It does not configure operating-system accounts.
It does not configure filesystem permissions.
It does not persist production private keys.
It does not provide TPM-backed non-exportable keys.
It does not prove protection against administrators
or software running under the same authorized account.

All current tests use temporary in-memory identities.

Cross-account isolation must be tested separately.