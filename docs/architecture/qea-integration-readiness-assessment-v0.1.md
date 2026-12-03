# QEA Integration Readiness Assessment v0.1

**Date:** 2026-11-29  
**Status:** Repository-grounded assessment; design only  
**Scope:** Current QnEform QCM-14/QCM-15 branch and current L8P main-branch implementation  
**Purpose:** Identify what can be integrated safely, what is missing, and what must not be assumed.

---

## 1. Executive assessment

The architectural fit is strong, but the current implementations are not yet ready for direct runtime integration.

QnEform has a portable compilation identity manifest and an Ed25519 signed wrapper candidate. L8P has a native attestation data model, canonical JSON handling, BLAKE3 payload hashing, and structural validation. The systems have complementary responsibilities, but the inspected code does not yet provide a complete, mutually interoperable verification and trust-policy boundary.

**Recommendation:** proceed with a versioned adapter contract and evidence-exchange design, but do not connect the runtimes or change either native wire format yet.

## 2. QnEform findings

Inspected branch: qcm15/ed25519-implementation.

### QCM-14 portable manifest

The QCM-14 v1 manifest records:
- compilation-envelope schema;
- compiler package version;
- Semantic IR schema version;
- SHA-256 source digest;
- SHA-256 Semantic IR module fingerprint;
- SHA-256 proof-obligation fingerprint.

It does not embed the source text or complete Semantic IR. A receiving verifier must obtain those inputs independently to check the recorded identities. The manifest is an identity/provenance record, not a proof of compiler correctness.

### QCM-15 signed wrapper

The QCM-15 wrapper:
- preserves exact canonical QCM-14 bytes;
- identifies the signing profile and key ID;
- signs a domain-separated, length-delimited message;
- verifies Ed25519 signatures strictly;
- evaluates signer authorization separately from signature validity;
- scopes a trusted key to a role and exact compiler package version;
- evaluates activation, expiry, and revocation using verifier-supplied time.

### QnEform gaps relevant to QEA

- TrustPolicy is supplied to the verifier as an in-memory object; no canonical portable policy artifact or policy-signature/root-of-trust mechanism is implemented in this branch.
- Production key generation, custody, HSM integration, key ceremonies, trusted timestamping, and durable revocation distribution are not implemented.
- The signed manifest does not contain the complete source or IR and does not prove compiler correctness.
- No physical quantum execution or hardware attestation is implemented.

## 3. L8P findings

Inspected repository: L_8_P, main branch.

### Native L8/1.0 structure

The inspected Rust crate models the L8/1.0 attestation fields:
- version, identifier, subject, and claim;
- Unix-nanosecond and RFC3339 timestamp fields;
- previous-attestation reference;
- signature and public-key fields;
- witness array and metadata.

The native format must remain authoritative for L8P attestations.

### Canonicalization and hashing

The crate provides canonical JSON encoding and BLAKE3 hashing. Its signing-payload helper removes the top-level sig, auth_sig, and wit fields, canonical-encodes the remaining object, and hashes those bytes with BLAKE3.

The canonical encoder sorts object keys but its own source comment notes that it does not reject duplicate keys in a programmatically constructed Value::Object. The decoder rejects non-canonical input, but callers can construct Value objects directly. This is a security-boundary item to review before any QEA signing or verification adapter relies on programmatically constructed values.

### Structural validation boundary

The inspected Attestation validator checks field presence and types and dispatches claim-body parsing. Its source explicitly states that it does not verify signatures, previous-chain linkage, witness validity, or Level semantics.

Only succession and identity_revocation action bodies have established typed field schemas in this repository. Other known claim bodies remain validated-but-untyped by design. QEA must not invent a new L8/1.0 claim schema to simplify integration.

The repository status also identifies l8_reference as not yet ported into this repository. The current Rust crate therefore must not be treated as the complete L8P trust/ledger/verifier/observer stack.

### Subsequent L8P lineage review — 2026-12-02

The L8P companion PR now contains a separate, repository- and Library-grounded lineage reconciliation. It identifies the native L8/1.0 codec, the root-level v2.0a Python reference modules already present in `L_8_P`, the original archived `l8_reference` package, the distinct `solid-doodle` evidence-service workspace, the historical v0.9 prototype, and the H1/`l8p_core` lineage.

This supplements rather than silently rewrites the 2026-11-29 L8P snapshot above. The root-level Python modules are undocumented and not independently tested in this pass; the archived `l8_reference` source has 65 local tests passing but unresolved crypto-profile, canonicalization, witness, consensus, and durability issues. The separate evidence-service workspace has 164 local tests passing but remains a distinct SHA-256 service contract. None is a production-qualified QEA trust bridge.

See [L8P lineage reconciliation](https://github.com/knappchristophercort-source/L_8_P/blob/qea/architecture-charter-v0.1/docs/qea/QEA-L8P-lineage-reconciliation-v0.1.md). Native formats remain unchanged; direct runtime integration remains deferred.

### L8P profile reconciliation update — 2026-12-02

The companion L8P review has identified an operation-specific profile discrepancy that must be carried into QEA design. Master Specification v1.4 defines canonical JSON/JCS as primary, CBOR as secondary, BLAKE3/SHA3-256 for general hashing, and SHA-256 for the attestation signature payload after removing `sig` and `wit`. The current L8P codec's helper instead uses BLAKE3 and removes `sig`, `auth_sig`, and `wit`.

The separate Excavation II/III and V0008-golden-v2 lineage preserves deterministic CBOR/SHA-256 rules. Later RC Decision Register v0.2 / Decision Closure v0.3 classify core L8 evidence/ledger SHA-256 as frozen and BLAKE3 as a future/replacement candidate; H1.5 has a profile-scoped transitional SHA3-256 path that is not ratified. These later owner/release decisions do not formally amend Master v1.4, so the cross-document authority relationship remains unresolved.

V0008-golden-v2 is preserved, but its embedded witness public key is 32 zero bytes. The companion V0008 extension artifact maps the same witness identity ID to a deterministic public key that verifies all three Golden Vector outer witness signatures under the Sign-Off #2 formula. The Golden file is therefore checkable only with an external key mapping that currently lives in an artifact marked NOT GOLDEN; preserve the original bytes and require a ratified, versioned key registry or successor vector. H1.1–H1.5 remain frozen at their archived revision. These profiles must not be collapsed into a generic “L8P hash” field.

For QEA, L8P profile identifier, serialization profile, operation-specific digest algorithm, signed-byte definition, and verifier result must be explicit exchange metadata. Do not select or translate among L8P profiles in the QEA adapter until the owner ratifies their relationship. The detailed record is in the companion [L8P lineage reconciliation](https://github.com/knappchristophercort-source/L_8_P/blob/qea/architecture-charter-v0.1/docs/qea/QEA-L8P-lineage-reconciliation-v0.1.md).

## 4. Cross-system compatibility findings

| Concern | QnEform | L8P | QEA requirement |
|---|---|---|---|
| Native serialization | Versioned binary manifest | Profile-dependent: Master v1.4 JSON/JCS; Excavation III deterministic CBOR; current codec restricted JSON | Preserve exact profile and bytes |
| Hash/signature operations | SHA-256 | Profile/operation-dependent: Master v1.4 BLAKE3 general hash + SHA-256 signature payload; later RC core SHA-256; H1.5 SHA3 transitional | Carry exact profile, operation, algorithm, and input definition |
| Signature profile | Ed25519 QCM-15 candidate | Native signature fields; verifier not in inspected crate | Never infer equivalence |
| Trust policy | Verifier-supplied in-memory policy | Full policy/verifier stack not present in inspected crate | Explicit policy mapping and root of trust |
| Claim semantics | Compilation identity and provenance | L8/1.0 claims | Separate native claims from exchange metadata |
| Chain/witness verification | Not provided by QCM-15 alone | Not provided by inspected structural validator | Independent verifier responsibilities |
| Physical execution evidence | Not implemented | Not established by inspected crate | Separate hardware evidence profile |

A 32-byte SHA-256 digest and a 32-byte BLAKE3 digest are not interchangeable. Every digest must retain its algorithm, domain, input definition, and format version.

## 5. Integration blockers

### P0 — resolve before a trusted cross-system adapter

1. Reconcile the complete L8P reference implementation and the unported l8_reference lineage against the current L8/1.0 Rust/Python repository.
2. Identify the authoritative L8P signature-verification, chain-linkage, witness-validation, and policy-evaluation implementation. The inspected Rust structural validator does not provide these checks.
3. Audit duplicate-key handling for programmatically constructed L8P Value objects before they reach canonical signing-payload generation.
4. Define how a QnEform signing key becomes an authorized external identity under L8P policy. A valid QCM-15 signature is not L8P authorization.
5. Define an authenticated, versioned trust-policy artifact and root-of-trust lifecycle for QCM-15. An in-memory TrustPolicy is not a durable trust-policy distribution mechanism.

### P1 — required before interoperability release

6. Specify a QEA Evidence Exchange Envelope with exact byte-preservation rules, schema/version identifiers, digest algorithm labels, and bounded parsing.
7. Specify explicit verification outcomes and the evidence required for each outcome.
8. Define trusted-time, revocation, key succession, and historical-verification semantics across the two trust domains.
9. Define replay protection and transaction/challenge binding separately from static signatures.
10. Establish independent cross-language and cross-implementation conformance vectors.

### P2 — later capability work

11. Define simulator and physical-hardware execution evidence profiles.
12. Evaluate hybrid and post-quantum signature generations without silently replacing historical cryptographic identities.
13. Add transparency-log and long-term evidence-preservation integration only after the trust and evidence semantics are stable.

## 6. Safe integration sequence

1. Keep both native formats unchanged.
2. Specify an exchange envelope as a separate QEA artifact, not as a new L8/1.0 claim type.
3. Preserve exact QCM-14 bytes and the QCM-15 signed wrapper bytes as opaque native evidence.
4. Let an independent verifier validate QCM-15 signature and QnEform signer policy.
5. Let an independent L8P verifier validate L8P-native signatures, chain, witnesses, and authorization.
6. Bind the resulting verification reports to the exchange artifact without treating one system's PASS as the other's authorization.
7. Add end-to-end tests for tampering, replay, policy downgrade, key revocation, stale evidence, unavailable verifiers, and format-version mismatch.

## 7. Current readiness decision

**Architecture:** suitable to proceed.  
**Documentation and adapter design:** suitable to proceed.  
**Direct runtime integration:** deferred.  
**Production trust bridge:** not ready.  
**Native format changes:** not authorized.  
**Production key infrastructure:** not ready.

This assessment is based on the inspected repository branches and files listed in this document. It is not a full security audit, complete L8P lineage reconciliation, or cryptographic certification.

**Governing rule:** integrate evidence and verification boundaries, not assumptions.
