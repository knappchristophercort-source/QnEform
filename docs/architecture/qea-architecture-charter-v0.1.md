# QEA — Quantum Evidentiary Architecture
## Architecture Charter v0.1

**Status:** Foundational draft for technical review; strategic direction adopted  
**Date:** 2026-11-29  
**Systems:** QnEform and Level 8 Protocol (L8P)  
**Core principle:** Two first-class systems. One shared architectural mission.

---

## 1. Mission

QEA establishes an interoperable architecture in which advanced computational artifacts can be identified, authenticated, independently evaluated, and preserved with explicit provenance and limits on what the evidence proves.

QEA is intended to support quantum, classical, and hybrid computational workflows. It does not assume that a cryptographic signature proves a computation correct, that a compiler is correct because it emitted an attestation, or that a simulator result is evidence of physical quantum execution.

**Mission statement:** Make advanced computation independently verifiable, accountable, and evidentially durable.

## 2. First-class system sovereignty

QnEform and L8P are co-equal systems within QEA.

### QnEform — computational system

QnEform owns its language, syntax, compiler pipeline, semantic model, intermediate representation, proof obligations, execution adapters, and quantum/classical backend integrations.

QnEform must remain buildable, testable, releasable, and useful without L8P.

### Level 8 Protocol — trust and evidence system

L8P owns its identity, attestation, witness, provenance, verification, governance, and evidence-preservation protocols.

L8P must remain buildable, testable, releasable, and useful without QnEform.

### Sovereignty invariants

1. Neither project is a plugin, submodule, product tier, or subordinate service of the other.
2. Neither project may require the other's runtime to validate its native artifacts.
3. Each retains its own repository, release lifecycle, tests, security review, governance, and product identity.
4. Integration occurs through documented, versioned interfaces and adapters.
5. A failed, compromised, unavailable, or discontinued integration must not disable either standalone system.
6. No existing implementation is rewritten solely to create superficial uniformity.

## 3. Architectural planes

QEA describes cooperating planes. These are logical responsibilities, not a mandated deployment topology.

1. **Computational plane — QnEform:** source processing, compilation, semantic IR, proof obligations, and backend-facing artifacts.
2. **Execution plane — external infrastructure:** classical machines, simulators, quantum processors, and other execution services. QEA must distinguish simulator evidence from hardware evidence.
3. **Evidence plane — L8P and native project evidence:** identity, signed claims, provenance, verification outcomes, witness records, and preservation.
4. **Constitutional and governance plane — shared QEA principles with project-local authority:** each project retains its own governance and release authority. L8P provides trust, attestation, and evidence-governance capabilities where explicitly adopted; it does not govern QnEform.
5. **Temporal continuity:** timestamps, sequence relationships, key lifecycle events, algorithm generations, and historical verification context. A timestamp is trusted only when its source and assurance level are explicit.

## 4. Integration boundary

QEA uses an adapter-based integration model.

- QnEform continues to produce its native QCM artifacts.
- L8P continues to produce and validate its native L8/1.0 attestations.
- An integration adapter may bind references to native artifacts, their exact byte identities, relevant schema/version identifiers, and verification reports.
- Native artifacts remain intact. An adapter must not silently rewrite, normalize, or re-sign an artifact under another system's identity.
- The first cross-system exchange envelope is **not yet specified or ratified**. Its schema, canonical encoding, versioning, size limits, and conformance vectors require a separate design decision.
- The adapter must preserve the distinction between a statement, its signature, signer authorization, verifier decision, and underlying observation.

### No implicit trust transfer

A QnEform signature does not automatically make its signer an authorized L8P identity. An L8P witness does not automatically certify compiler correctness. A valid L8P attestation does not prove physical execution occurred unless the claim is supported by suitable execution evidence.

Each receiving system evaluates the evidence under its own explicit trust policy. Cross-domain trust requires an explicit, auditable policy mapping.

## 5. Preserve native cryptographic domains

QEA does not mandate a single hash, signature, serialization, or key-management scheme across both systems.

The current QnEform QCM-14/QCM-15 work uses a canonical binary compilation manifest with SHA-256 identities and an Ed25519 signed wrapper. QCM-15 is an implementation candidate and is not production key infrastructure.

The current L8P repository's L8/1.0 implementation uses canonical JSON and BLAKE3 as its primary serialization/hash profile. Its Rust and Python implementations have a cross-language parity requirement. Other historical L8P format lineages are not to be reintroduced without explicit reconciliation.

These native formats must not be collapsed or silently converted. QEA should preserve each native byte representation and identify it explicitly at the integration boundary.

### Cryptographic agility

1. Ed25519 and other classical public-key systems are not post-quantum signature schemes.
2. Hash functions require a separate quantum security assessment; do not label a hash algorithm quantum-proof.
3. QEA will evaluate classical, hybrid, and post-quantum profiles as separately versioned generations.
4. NIST-standardized post-quantum algorithms may be evaluated, but no algorithm is selected by this charter.
5. Migration must preserve historical verification context, algorithm identifiers, policy versions, and key lifecycle evidence.
6. No private keys, trust roots, or production credentials are shared merely because the systems interoperate.

## 6. Evidence semantics and claim discipline

QEA implementations must distinguish at least:

- **Artifact identity:** which exact bytes or canonical object are referenced.
- **Authentication:** whether a signature validates under a public key.
- **Authorization:** whether the key was permitted for the relevant role, scope, and policy at the verifier's evaluation point.
- **Provenance:** which declared process, toolchain, identity, and inputs are associated with an artifact.
- **Reproducibility:** whether an independent process can reproduce a result under specified conditions.
- **Correctness:** whether the computation or compiler satisfies a defined correctness argument.
- **Execution evidence:** what a simulator or physical backend actually reports and what assurance supports that report.
- **Physical observation:** what was measured, by which instrument or service, and under which limitations.

These are separate claims. Passing one category must never be presented as proof of another.

QEA uses explicit outcomes such as PASS, FAIL, REJECTED, and INCONCLUSIVE only when their meanings and evidence requirements are specified. Missing evidence is not affirmative evidence of compromise or correctness.

## 7. Failure isolation and recoverability

- Either system must continue to operate in standalone mode.
- The integration adapter must fail closed when required identity, signature, policy, schema, or provenance checks are missing or inconsistent.
- Integration failure must not mutate or corrupt native artifacts.
- Evidence should remain inspectable when one system is unavailable.
- Version incompatibility must produce an explicit unsupported/inconclusive result, not permissive fallback.
- Recovery and separation procedures must be tested before production adoption.

## 8. Repository and release strategy

For the initial phase:

- Keep QnEform and L8P in their existing repositories.
- Preserve the L8P main-branch baseline independently before integration changes.
- Use separate QEA working branches and reviewable pull requests.
- Do not create a monorepo or shared runtime dependency at this stage.
- Keep the charter and interface documents versioned in both repositories until a dedicated QEA governance/documentation repository is established.
- Record cross-repository changes with matching document versions and explicit references.
- Do not merge to either default branch without review and explicit approval.

## 9. Development sequence

1. **Foundation:** reconcile current source, branches, formats, tests, and decisions in both repositories.
2. **Contract:** specify the QEA Evidence Exchange Envelope and adapter API without changing native formats.
3. **Compilation integration:** bind QCM-14/QCM-15 artifacts to L8P evidence references; preserve independent verification.
4. **Trust mapping:** define explicit identity, role, scope, policy-version, revocation, and key-lifecycle rules across domains.
5. **Execution evidence:** define simulator and hardware evidence profiles, including assurance limits.
6. **Cryptographic longevity:** evaluate hybrid and post-quantum migration profiles and historical verification.
7. **Adversarial validation:** test tampering, replay, downgrade, cross-domain confusion, policy fork, revocation, unavailable services, and partial failure.
8. **Release:** publish an integrated reference implementation only after both standalone test suites and integration conformance tests pass.

## 10. Acceptance criteria for the first integration milestone

The first milestone is accepted only when:

- Both standalone repositories remain independently buildable and testable.
- The exact native QnEform and L8P artifact bytes are preserved.
- The exchange contract has a versioned schema and canonical test vectors.
- Signature validity and signer authorization remain separate.
- Trust mapping is explicit, scoped, versioned, and fail-closed.
- A third party can inspect the evidence without relying on the originating runtime.
- Negative tests demonstrate that tampering, replay, downgrade, stale policy, and cross-domain trust confusion are rejected or marked inconclusive.
- Documentation makes no unsupported claim about compiler correctness, quantum hardware execution, physical-state truth, or post-quantum security.

## 11. Decision register

| Decision | Status |
|---|---|
| QEA is the shared architectural umbrella | Adopted strategic direction; charter under technical review |
| QnEform and L8P remain co-equal and independently sovereign | Adopted foundational invariant |
| Separate repositories and release lifecycles | Adopted for initial phase |
| Adapter-based integration | Adopted architectural direction |
| Preserve native QnEform and L8P formats | Adopted architectural direction |
| Shared exchange-envelope wire format | Deferred; requires separate specification |
| Shared cryptographic suite | Rejected as a default assumption |
| Post-quantum algorithm selection | Deferred; requires threat model and evaluation |
| Monorepo or shared runtime dependency | Deferred; not permitted in initial phase |
| Production deployment | Not authorized by this charter |

## 12. Change control

This charter is a design baseline, not evidence that integration features are implemented. Changes require a dated revision, rationale, compatibility impact, and review by both project workstreams.

**QEA principle:** Unified architecture. Independent sovereignty.

**L8P principle retained:** Not the Judge — The Witness.
