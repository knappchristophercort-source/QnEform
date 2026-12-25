# QEA — Master Specification v1.4 Conformance Register
## Engineering Register v0.1

**Status:** Non-normative implementation control document  
**Authority:** L8 Protocol Master Specification v1.4 remains authoritative for L8P requirements. This register does not amend it.  
**Scope:** QEA integration between native QnEform QCM artifacts and native L8P attestations  
**Working branch:** `qea/architecture-charter-v0.1`

---

## 1. Purpose and control rule

This register converts the existing QEA charter and integration-readiness assessment into an implementation-facing conformance map.

It is subordinate to Master Specification v1.4. It is not a replacement specification, does not create new L8P semantics, and does not authorize production integration.

**Control rule:** where an implementation differs from Master Specification v1.4, the implementation is recorded as nonconforming until corrected or formally resolved through the established project authority. Historical implementation artifacts are preserved as historical evidence; they are not silently promoted to normative authority.

The QEA exchange boundary must preserve the native bytes and native verification rules of both systems.

## 2. Conformance matrix

| ID | Requirement / invariant | Authority or source | Current evidence | Status |
|---|---|---|---|---|
| QEA-C01 | L8P primary serialization is UTF-8 JSON canonicalized with RFC 8785 JCS. | Master Specification v1.4, Attestation Specification | L8P PR #1 now contains an isolated Rust `vr-jcs 0.4.1` and Python `jcs 0.3.0` qualification harness. The latest exploratory jobs pass Appendix B and strict-input tests, but candidate selection, full profile integration, and the timestamp boundary remain open. | **PARTIAL — candidate qualification passes; v1.4 integration open** |
| QEA-C02 | CBOR is the secondary L8P serialization, not a replacement for primary JSON/JCS. | Master Specification v1.4 | Historical CBOR-centered Excavation II/III artifacts exist. | **CONTROL — preserve history; do not substitute** |
| QEA-C03 | L8P general evidence hashing uses BLAKE3 primary and SHA3-256 fallback. | Master Specification v1.4 | QEA readiness assessment reports BLAKE3 in the inspected codec. Full fallback and profile behavior not demonstrated. | **PARTIAL — verify** |
| QEA-C04 | L8P attestation signature payload is SHA-256 over canonical JSON after removing top-level `sig` and `wit`. | Master Specification v1.4 | L8P PR #1 now has a shared fixed vector proving the expected canonical signing-view bytes and SHA-256 digest. Python 3.12 uses the external JCS candidate and verifies a deterministic Ed25519 signature end-to-end; the native Rust suite matches the same canonical bytes/digest and tests the top-level exclusions. The Rust test still uses the restricted integer-only candidate encoder, and neither test path is the production signing path. | **BLOCKER — provisional digest probe exists; production path not conformant** |
| QEA-C05 | L8P signatures use Ed25519 (RFC 8032); ECDSA P-256/RFC 6979 is the stated fallback; RSA is prohibited for new attestations. | Master Specification v1.4 | The QEA readiness assessment identifies a native L8P data model, but does not establish end-to-end signature verification in the inspected Rust crate. | **OPEN — verify implementation path** |
| QEA-C06 | L8P timestamps preserve the triple anchor: unsigned Unix nanoseconds, RFC3339 UTC, and monotonic sequence. | Master Specification v1.4 | Fields are represented in the native tuple; complete cross-field and ledger-sequence enforcement is not established by the QEA assessment. | **OPEN — qualify** |
| QEA-C07 | QnEform QCM-14 manifest bytes are preserved exactly inside QCM-15. | QCM-14/QCM-15 implementation and QEA readiness assessment | QCM-15 implementation signs and retains exact canonical manifest bytes; tests cover round-trip and exact-byte preservation. | **IMPLEMENTED IN CANDIDATE — retain tests** |
| QEA-C08 | QCM-15 Ed25519 signature validity and signer authorization are separate outcomes. | QCM-15 implementation and QEA charter | QCM-15 exposes separate signature and authorization results; authorization includes role, exact compiler version, activation, expiry, and revocation checks. | **IMPLEMENTED IN CANDIDATE — policy durability remains open** |
| QEA-C09 | A QCM-15 signature does not prove compiler correctness, source availability, or physical quantum execution. | QEA charter and readiness assessment | QCM-14 records source, IR, and proof-obligation digests, not complete source/IR; no physical execution attestation is established. | **REQUIREMENT — enforce claim limits** |
| QEA-C10 | L8P structural validation must not be represented as cryptographic, chain, witness, or level verification unless those checks actually execute. | Master Specification v1.4 and QEA readiness assessment | The inspected Rust validator is described as structural and explicitly does not verify signatures, previous-chain linkage, witness validity, or Level semantics. | **BLOCKER — label and separate verifier stages** |
| QEA-C11 | Cross-domain trust is explicit, scoped, versioned, and fail-closed. No implicit trust transfer. | QEA charter | QCM-15 policy is supplied as an in-memory object; portable signed policy and durable root-of-trust distribution are not implemented. | **OPEN — policy transport and trust root** |
| QEA-C12 | QEA exchange preserves both native artifacts and identifies each format/profile explicitly. | QEA charter | Charter adopts byte-preserving adapter integration; exchange envelope is not yet specified. | **OPEN — contract required** |
| QEA-C13 | Unsupported versions, missing evidence, and verification uncertainty produce explicit rejection or inconclusive outcomes, not permissive fallback. | QEA charter | Charter states fail-closed behavior; cross-system negative conformance vectors are not yet present. | **OPEN — tests required** |
| QEA-C14 | QnEform and L8P remain independently buildable, testable, releasable, and verifiable. | QEA charter | Separate repositories and release lifecycles are retained. Current QnEform README still describes a pre-QEA boundary; QEA branch README adds the co-equal-system model. | **PARTIAL — verify both baselines** |

## 3. Immediate implementation blockers

### B1 — L8P signature-payload profile mismatch

Master Specification v1.4 defines the signature payload as:

1. Start with the L8P attestation object.
2. Remove the top-level `sig` and `wit` fields.
3. Canonicalize using the primary JSON/JCS profile.
4. Compute SHA-256 over those canonical bytes.

The historical helper in the native codec uses BLAKE3 and removes `sig`, `auth_sig`, and `wit`. L8P PR #1 preserves that helper and now has a fixed cross-language vector: Python's isolated external JCS lane verifies Ed25519 over the expected SHA-256 digest; native Rust tests match the canonical bytes/digest and confirm that changing top-level `sig`/`wit` does not change it while changing `auth_sig` does. The native Rust test still uses the restricted integer-only candidate encoder, and the external JCS dependency is not wired into production signing. This is meaningful test evidence, not full v1.4 conformance.

These are not equivalent operations. An implementation must not claim v1.4 conformance until this path is reconciled and tested. In particular, do not silently change the master specification to match an implementation helper.

Required tests:
- fixed canonical attestation input and expected canonical byte sequence;
- expected SHA-256 signing-payload digest;
- signature verification against the exact digest/input contract;
- proof that `sig` and `wit` are excluded;
- proof that other fields, including any extension fields, remain covered;
- negative tests for altered fields, duplicate keys, malformed UTF-8, and noncanonical input.

### B2 — JCS qualification

A key-sorting JSON encoder is not, by itself, proof of RFC 8785 conformance.

L8P PR #1 runs isolated Rust `vr-jcs 0.4.1` and Python `jcs 0.3.0` qualification jobs against the 26 RFC 8785 Appendix B binary64 vectors, UTF-16 property ordering, shared adversarial cases, and strict-input rejection tests. The latest Python candidate job also passes the new signature vector; the Rust candidate job is separately tracked. The native Rust and Python codec suites pass, including the new native digest test. This qualifies scoped candidate behavior only; it does not select a production dependency, resolve the v1.4 restricted-number/timestamp interaction, or establish a production canonicalization/signing path. The historical integer-only encoder remains separate.

### B3 — Verification-stage separation

The integration adapter must expose separate results for:
- parse/schema validity;
- canonical encoding validity;
- artifact digest validity;
- cryptographic signature validity;
- signer authorization under a named policy version;
- key lifecycle/revocation status;
- chain and witness validation, where applicable;
- provenance and execution-evidence sufficiency.

A single boolean such as `verified: true` is insufficient unless its exact assurance meaning is defined and all required stages have passed.

### B4 — Portable trust-policy evidence

QCM-15 currently demonstrates verifier-supplied policy evaluation, but the readiness assessment identifies no canonical portable policy artifact or policy-signature/root-of-trust mechanism in the inspected branch.

Before cross-system production use, define how a verifier obtains and authenticates:
- policy bytes and schema version;
- policy authority and root of trust;
- policy sequence and predecessor/checkpoint;
- activation and expiry;
- key additions, rotation, revocation, and succession;
- rollback protection and stale-policy detection.

An in-memory policy object is useful for tests; it is not a durable distributed trust system.

## 4. Exchange-envelope requirements — design input only

The QEA charter already defers the exchange-envelope schema. The following are requirements for that future contract, not a ratified wire format.

The envelope must carry, at minimum:

1. Envelope schema identifier and version.
2. Native artifact type and native schema/profile identifier for each enclosed or referenced object.
3. Exact native artifact bytes, or an unambiguous content-addressed reference plus independently retrievable bytes.
4. Digest algorithm identifier and digest value for every byte sequence.
5. Producer identity/key identifier as declared by the native artifact.
6. Claimed toolchain/compiler and version, where relevant.
7. Provenance references and source/IR/proof-obligation identities where supplied.
8. Verification report with verifier identity, verifier implementation/version, policy identifier/version, evaluation time, and separate result dimensions.
9. Explicit evidence class: source, compiler output, simulator report, hardware/backend report, or physical measurement.
10. Explicit limitations and unsupported claims.

The envelope must not:
- rewrite or normalize native artifact bytes;
- re-sign one system's artifact as though it originated in the other system;
- treat a valid signature as proof of authorization or correctness;
- treat simulator output as physical-hardware evidence;
- treat an L8P witness as automatic certification of QnEform compiler correctness;
- collapse BLAKE3 artifact identity, SHA-256 signature-payload digest, and QCM-15 SHA-256 manifest identities into one unlabeled digest field.

## 5. Proposed verification result model

This is a reporting model for implementation discussion, not a new L8P claim schema.

| Dimension | Example outcomes |
|---|---|
| Envelope | VALID / INVALID / UNSUPPORTED |
| Native artifact parsing | VALID / INVALID / UNSUPPORTED |
| Canonical encoding | VALID / INVALID / NOT_APPLICABLE |
| Artifact digest | MATCH / MISMATCH / NOT_CHECKED |
| Signature | VALID / INVALID / NOT_CHECKED |
| Authorization | AUTHORIZED / UNAUTHORIZED / POLICY_MISSING / POLICY_STALE / INCONCLUSIVE |
| Provenance | SUFFICIENT / INSUFFICIENT / UNAVAILABLE |
| Chain/witness | VALID / INVALID / INCOMPLETE / NOT_APPLICABLE |
| Execution evidence | SIMULATOR / HARDWARE_REPORT / PHYSICAL_MEASUREMENT / NONE / UNVERIFIED |
| Overall | ACCEPTED_FOR_DECLARED_SCOPE / REJECTED / INCONCLUSIVE |

The overall result must be derived from a documented policy. It must not erase the individual results. A successful cryptographic check must not override an authorization failure or missing provenance.

## 6. Required conformance test groups

| Group | Minimum negative and positive cases |
|---|---|
| Canonicalization | RFC 8785 vectors; Unicode; escaping; ordering; duplicate keys; floats prohibited; malformed UTF-8 |
| L8P signing profile | Exact v1.4 SHA-256 preimage; field exclusion; signature mutation; key mutation; unknown extension preservation |
| QCM-15 preservation | Exact QCM-14 byte retention; truncation; trailing bytes; altered manifest; altered key ID; unsupported profile |
| Authorization | Missing policy; wrong policy version; wrong role; compiler scope mismatch; not-yet-valid; expired; revoked; duplicate key identity |
| Replay and freshness | Reused envelope ID; stale policy; stale checkpoint; sequence rollback; timestamp mismatch |
| Cross-domain confusion | QCM signature presented as L8P signature; L8P witness presented as compiler proof; algorithm-ID substitution; format downgrade |
| Failure isolation | Missing L8P service; missing QnEform service; malformed response; unavailable revocation data; unsupported version |
| Evidence semantics | Simulator represented as hardware; digest represented as correctness proof; missing source/IR; unverifiable provenance |

Every vector must record its exact input bytes, expected result by dimension, and the implementation/version that produced the result.

## 7. Execution order

1. **Freeze the conformance baseline:** retain Master Specification v1.4 and this register as subordinate implementation tracking.
2. **Complete L8P JCS qualification:** retain the passing isolated candidate evidence, finish dependency/provenance review and cross-language acceptance criteria, and keep numeric/timestamp profile questions isolated.
3. **Complete the v1.4 signature path:** connect the exact SHA-256 / `sig`+`wit` rule only to an approved canonicalization profile, then prove end-to-end Ed25519 verification with independent fixed vectors. The existing helper remains provisional.
4. **Qualify QCM-15 independently:** preserve exact manifest bytes and retain separate signature/authorization outcomes.
5. **Specify the exchange envelope:** only after the native profiles are independently testable; do not alter native formats.
6. **Build cross-domain negative tests:** especially signature/authorization confusion, replay, stale policy, and downgrade.
7. **Run standalone and integration CI:** no release claim until both native systems and the adapter pass their own required suites.

## 8. Current disposition

- **Architecture:** QEA adapter-based, co-equal systems; existing charter is a draft baseline.
- **Authority:** Master Specification v1.4 remains controlling for L8P.
- **QnEform:** QCM-14/QCM-15 implementation candidate; signed compilation attestation does not establish compiler correctness or physical execution.
- **L8P:** candidate JCS and v1.4 signature-payload probes now exist and their scoped CI jobs pass; full canonicalization/profile integration, timestamp handling, cryptographic verification, chain/witness validation, and verifier conformance remain open.
- **Exchange envelope:** not specified or ratified.
- **Production integration:** not authorized.
- **Next engineering gate:** finish candidate dependency review and define the exact v1.4 canonicalization/signature boundary without changing historical evidence or promoting a candidate prematurely.

**QEA principle:** Unified architecture. Independent sovereignty.  
**L8P principle:** Not the Judge — The Witness.


## 9. Source and CI evidence update — 2026-12-24

This section synchronizes the QEA register with the current L8P adoption and candidate-qualification branches. It is an implementation-status update only; Master Specification v1.4 remains unchanged.

### L8P native adoption PR #1

- Repository: `knappchristophercort-source/L_8_P`.
- Branch: `qea/architecture-charter-v0.1`.
- Head: `b7074e7d30186ec8a20a538cb86f47d584c3863a`.
- Status: draft, open, unmerged.
- Exploratory JCS workflow run #21: success. Rust 1.75 / `vr-jcs 0.4.1` and Python 3.12 / `jcs 0.3.0` jobs passed their strict-input and Appendix B qualification tests.
- Native codec workflow run #220: success. Rust tests/release build and Python codec tests passed.

### L8P dependency-qualification PR #2

- Branch: `qea/jcs-dependency-qualification-spike`.
- Head: `ca365d584606810439d231d27ec242536fd787cc`.
- Base: L8P PR #1 branch; this is stacked experimental work, not an independent production branch.
- Status: draft, open, unmerged.
- Exploratory Python JCS workflow run #4: success. Native codec workflow run #187: success.
- Scope remains isolated qualification. No production dependency approval or canonicalizer substitution is implied.

### QnEform QEA PR #11

- Repository: `knappchristophercort-source/QnEform`.
- Branch: `qea/architecture-charter-v0.1`.
- Head before this register update: `c9c644e50c63d9bb19e752ac9a1ba43c2e5dfc68`.
- Status: draft, open, unmerged.
- QnEform CI run #191: success.

### Remaining controls

1. The Rust and Python external candidates have passed the scoped exploratory suites; full dependency provenance, license/transitive review, exact shared acceptance corpus, and owner approval remain required before any production selection.
2. The v1.4 signature-payload helper is provisional and still uses the historical encoder. Do not route production signatures through it until canonical bytes are produced by the approved v1.4 JCS path.
3. CLAR-008 remains open: the unsigned-64 nanosecond timestamp domain is not yet represented compatibly with the RFC 8785 binary64 number model. Preserve the current fail-closed/interim posture; do not round, stringify, narrow, or rewrite historical records by implementation guess.
4. The native L8P structural validator still does not establish signature, chain, witness, or Level verification. Candidate JCS CI does not close those independent requirements.
5. QEA remains adapter-based. Neither PR #1 nor PR #2 has been merged; no native evidence, persisted record, signature, or release state has been changed by this update.

**Disposition:** scoped candidate CI is green; full v1.4 conformance remains open; production integration remains unauthorized.


## 10. End-to-end signature-vector update — 2026-12-24

L8P PR #1 now contains a shared deterministic vector and two language-specific test paths:

- Shared fixture: `fixtures/v1_4_signature_payload_v0_1.json`.
- Canonical signing view: `{"a":1,"auth_sig":"old","meta":{"sig":"nested","wit":["keep"]},"name":"café"}`.
- SHA-256 digest: `6c04a449d9e1ed8dcae2c7e3d6a93bdd54bb57ab8ff28c49f211ac269e933a2c`.
- Python test uses pinned `jcs==0.3.0` and `cryptography==44.0.2`; it verifies the deterministic Ed25519 signature against the digest, rejects duplicate members/floats/unsafe integers, confirms only top-level `sig` and `wit` are excluded, and proves covered-field mutation invalidates the signature.
- Native Rust test uses the current restricted candidate encoder and existing SHA-256 dependency to reproduce the same canonical bytes/digest and test exact top-level exclusion behavior.

### CI evidence at L8P PR #1 head `44c175817763cea56a2ba297653d2918e4fddce9`

- Native codec workflow run #232: **success**. Rust 1.75 tests and release build passed; Python 3.12 tests passed.
- Exploratory JCS workflow run #29: **success**. Python 3.12 candidate qualification passed, including the new Ed25519 end-to-end tests; Rust 1.75 external candidate strict-input and Appendix B qualification also passed.
- Earlier runs #28 and #27 had successful candidate test jobs, but they predate the shared signature-vector addition.

### Assurance boundary

The fixed vector now demonstrates a real Ed25519 verification over the expected SHA-256 digest in the isolated Python candidate lane, plus matching canonical-byte/digest behavior in the native Rust lane. It does not establish that production Rust and Python verifiers share the same approved canonicalizer, and it does not resolve CLAR-008, schema admissibility of `auth_sig`, succession representation, chain linkage, witness verification, or policy authorization. The production signing path remains blocked.

## 11. CLAR-008 timestamp-boundary audit — 2026-12-24

L8P's current native Rust implementation was inspected directly after the end-to-end signature-vector work. The audit confirms the following implementation limits:

- `Value::Integer` is currently backed by `i64`; the decoder rejects integer tokens above `i64::MAX`.
- The provisional native JCS candidate encoder rejects values outside its exact safe-integer policy range, `[-(2^53-1), +(2^53-1)]`.
- The Python qualification helper independently rejects integers above `2^53-1`.
- A Rust regression test has been added to pin acceptance at `2^53-1`, candidate rejection at `2^53` and `i64::MAX`, and parser rejection at `i64::MAX+1` and `u64::MAX`.

**RFC precision note:** RFC 8785 requires JSON numbers to be expressible as IEEE-754 binary64 values and recommends strings for higher-precision or longer integers. The `2^53-1` cutoff is the current candidate's conservative safe-integer policy, not a literal RFC 8785 threshold. The full v1.4 `uint64` timestamp domain nevertheless cannot be assumed to round-trip through a binary64-based JCS number model.

### Disposition and controls

1. CLAR-008 remains OPEN and production-blocking.
2. Master Specification v1.4 remains authoritative and unchanged.
3. No timestamp conversion to string, rounding, truncation, narrowing, or historical-record rewrite is authorized by this audit.
4. No candidate package or alternate numeric profile is approved for production.
5. L8P's new boundary regression test is committed; CI for the latest L8P head is pending at the time of this register update.
6. The next engineering requirement is to evaluate subordinate, v1.4-preserving implementation strategies against the complete `uint64` domain, with cross-language byte parity and independent signature verification. No option is selected here.

**Disposition:** numeric incompatibility confirmed; fail-closed tests added; specification unchanged; production integration remains blocked.

## 12. Shared Rust/Python numeric-boundary corpus — 2026-12-24

L8P added a shared nine-case numeric-boundary fixture at `fixtures/jcs_numeric_boundary_v0_1.json` and executed it against the exploratory Rust `vr-jcs 0.4.1` candidate and Python `jcs 0.3.0` candidate. The fixture keeps exact source integers as decimal strings and distinguishes the exact binary64 integer value from the JCS shortest-round-trip decimal output.

### Results

- **Python 3.12 / jcs 0.3.0:** all nine expected canonical outputs passed. The corpus confirms that distinct source integers can alias after binary64 conversion, including adjacent nanosecond timestamps.
- **Rust 1.75 / vr-jcs 0.4.1:** explicit candidate-disposition tests passed, but the candidate rejects several integers it deems inexact, including the two nanosecond samples, while accepting other large values. For the exact value 2^63, Rust emits `9223372036854775808` while Python emits `9223372036854776000`, establishing a cross-language canonical-byte mismatch. Rust also accepts `u64::MAX+1`, which schema validation must reject for a v1.4 timestamp.
- **L8P CI:** exploratory JCS workflow #49 passed on commit `cb18ae1bb8b4299251500da0b173024168f4dd72`; native codec workflow #262 passed on the same commit.

A passing Rust test here means the candidate's observed accept/reject/output behavior is pinned and reproducible. It does **not** mean the Rust candidate has passed full RFC 8785 conformance.

### Conformance register disposition

1. CLAR-008 remains OPEN and production-blocking.
2. Neither candidate is approved for production signing or verification.
3. Master Specification v1.4 remains authoritative and unchanged.
4. No timestamp string conversion, numeric rounding, truncation, narrowing, or historical-record rewrite is authorized.
5. The next work item is to investigate the Rust accepted-integer serialization discrepancy and determine whether a different, independently qualified Rust JCS implementation can produce byte-identical output to Python across the shared corpus. Separately, the future-profile timestamp representation proposal remains unapproved.

**Disposition:** shared cross-language corpus established; Python expected outputs pass; Rust candidate behavior is characterized but not interoperable for at least one accepted numeric value; production integration remains blocked.
