# QCM-15 Signed Compilation Attestation — Implementation Candidate v0.1

Status: implementation candidate on `qcm15/ed25519-implementation`; not merged or production-approved.

## Implemented in this branch

- Pinned `ed25519-dalek = 3.0.0` with its default `fast` and `zeroize` features.
- Preserves the exact canonical QCM-14 v1 manifest bytes as the signed payload.
- Adds a strict, versioned signed wrapper with a fixed Ed25519 algorithm identifier.
- Uses domain-separated, length-delimited signing input.
- Verifies signatures with `VerifyingKey::verify_strict`.
- Adds verifier-supplied trust policy entries keyed by key ID.
- Enforces exact signer role and compiler package-version scope.
- Enforces activation, expiry and revocation using verifier-supplied evaluation time.
- Rejects duplicate key IDs and duplicate public keys across trust-policy identities.
- Returns cryptographic signature status separately from authorization status.
- Rejects malformed, truncated, oversized, unsupported and trailing-byte encodings.
- Includes positive, tamper, wrong-key, policy, expiry, revocation and RFC 8032 vector tests.

## Signed wrapper v1

All integer fields are unsigned big-endian. The wrapper is:

| Field | Encoding |
|---|---|
| Magic | Exact bytes `QNEFORM-SIGNED-PORTABLE-ATTESTATION\0` |
| Profile version | u16; currently 1 |
| Algorithm ID | u16; 1 = Ed25519 |
| Key ID | u16 byte length + UTF-8 bytes; 1–256 bytes |
| QCM-14 manifest | u32 byte length + exact canonical QCM-14 bytes; maximum 16 KiB |
| Signature | 64-byte Ed25519 signature |

The signature input is:

`QNEFORM-SIGNED-PORTABLE-ATTESTATION\0`
|| u16_be(profile_version)
|| u16_be(algorithm_id)
|| u16_be(key_id_byte_length)
|| key_id_utf8
|| u32_be(manifest_byte_length)
|| exact_QCM14_manifest_bytes

The key ID and algorithm are inside the signed input. A wrapper cannot relabel the signer or change the algorithm without invalidating the signature.

## API surface

Module: `src/signed_attestation.rs`

- `SignedPortableCompilationAttestation::sign`: sign a QCM-14 manifest with an explicitly supplied key and key ID.
- `sign_manifest_bytes`: validate canonical QCM-14 bytes, then sign those exact bytes.
- `from_canonical_bytes` / `to_canonical_bytes`: strict wrapper parser and canonical encoder.
- `verify_signature`: cryptographic verification only.
- `TrustedSigningKey` and `TrustPolicy`: explicit verifier-side authorization policy.
- `authorize`: policy evaluation only.
- `verify_and_authorize`: returns separate `SignatureStatus` and `AuthorizationDecision` fields.

Consumers must require both `SignatureStatus::Valid` and `AuthorizationDecision::Authorized`. An authorization result is not proof that a signature was valid; a valid signature is not proof that the signer was authorized.

## Trust-policy semantics

Each trusted key entry includes a key ID, public key, role, exact compiler package version, activation time, optional expiry, and optional revocation-effective time. The verifier supplies the expected policy version and evaluation time.

- Missing policy, unknown key, policy-version mismatch, role mismatch, compiler-scope mismatch, not-yet-active, expired and revoked entries fail closed.
- Expiry is exclusive: a key is expired when evaluation time is greater than or equal to the expiry.
- Revocation is effective when evaluation time is greater than or equal to the declared revocation time. There is no historical-signature exception based on signer-claimed time.
- No signer-supplied timestamp is treated as trusted time.
- No challenge or replay-prevention property is claimed by the signature alone.

## Security boundary

This implementation does not provide production key generation, private-key storage, HSM integration, key ceremonies, trusted timestamping, transparency-log inclusion, compiler correctness, reproducible builds, or physical quantum execution evidence.

The signing API accepts a caller-owned `SigningKey`; it does not create or persist keys. Test seeds are deterministic fixtures only and must never be reused as production keys.

QCM-15 remains an authentication and authorization layer over QCM-14 identity bytes. It does not alter QCM-14 compatibility or turn a compilation manifest into proof of compiler correctness.


## Reproducible checks

Run from the repository root with the stable Rust toolchain:

```sh
cargo fmt --all -- --check
cargo test --locked
```

The CI workflow runs these checks on pushes and pull requests targeting QCM-15 branches.
