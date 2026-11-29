//! Signed portable compilation attestations (QCM-15).
//!
//! QCM-14 canonical bytes remain the immutable payload. This module adds an
//! Ed25519 envelope and an explicit, verifier-supplied trust policy. Signature
//! validity and signer authorization are separate results; callers must
//! require both before treating an artifact as trusted.

use crate::portable_attestation::{PortableAttestationError, PortableCompilationAttestation};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

const MAGIC: &[u8] = b"QNEFORM-SIGNED-PORTABLE-ATTESTATION\0";
const SIGNING_DOMAIN: &[u8] = b"QNEFORM-SIGNED-PORTABLE-ATTESTATION\0";
const PROFILE_VERSION: u16 = 1;
const ED25519_ALGORITHM_ID: u16 = 1;
const SIGNATURE_BYTES: usize = 64;
const MAX_KEY_ID_BYTES: usize = 256;
const MAX_MANIFEST_BYTES: usize = 16 * 1024;
const MAX_POLICY_VERSION_BYTES: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignedAttestationError {
    Truncated,
    InvalidMagic,
    UnsupportedProfileVersion(u16),
    UnsupportedAlgorithm(u16),
    InvalidUtf8,
    EmptyField(&'static str),
    FieldTooLong,
    TrailingBytes,
    InvalidManifest,
    InvalidPublicKey,
    InvalidSignature,
    InvalidPolicy,
    InvalidKeyWindow,
    DuplicateKeyId,
    DuplicatePublicKey,
}

impl std::fmt::Display for SignedAttestationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated => write!(f, "signed attestation is truncated"),
            Self::InvalidMagic => write!(f, "signed attestation magic is invalid"),
            Self::UnsupportedProfileVersion(v) => {
                write!(f, "unsupported signed-attestation profile: {v}")
            }
            Self::UnsupportedAlgorithm(v) => write!(f, "unsupported signature algorithm: {v}"),
            Self::InvalidUtf8 => write!(f, "key identifier is not valid UTF-8"),
            Self::EmptyField(name) => write!(f, "field '{name}' must not be empty"),
            Self::FieldTooLong => write!(f, "signed-attestation field exceeds its size limit"),
            Self::TrailingBytes => write!(f, "signed attestation contains trailing bytes"),
            Self::InvalidManifest => {
                write!(f, "embedded QCM-14 manifest is invalid or non-canonical")
            }
            Self::InvalidPublicKey => write!(f, "Ed25519 public key is invalid"),
            Self::InvalidSignature => write!(f, "Ed25519 signature verification failed"),
            Self::InvalidPolicy => write!(f, "trust policy is invalid"),
            Self::InvalidKeyWindow => write!(f, "trust-key activation/expiry window is invalid"),
            Self::DuplicateKeyId => write!(f, "trust policy contains a duplicate key identifier"),
            Self::DuplicatePublicKey => write!(f, "trust policy assigns one public key to multiple identities"),
        }
    }
}

impl std::error::Error for SignedAttestationError {}

/// Canonical signed wrapper. The embedded QCM-14 bytes are retained exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedPortableCompilationAttestation {
    profile_version: u16,
    algorithm_id: u16,
    key_id: String,
    manifest_bytes: Vec<u8>,
    signature: [u8; SIGNATURE_BYTES],
}

impl SignedPortableCompilationAttestation {
    /// Sign the exact canonical QCM-14 representation using an explicitly
    /// supplied key. Key generation and private-key custody are caller-owned.
    pub fn sign(
        manifest: &PortableCompilationAttestation,
        key_id: &str,
        signing_key: &SigningKey,
    ) -> Result<Self, SignedAttestationError> {
        Self::sign_manifest_bytes(&manifest.to_canonical_bytes(), key_id, signing_key)
    }

    /// Sign canonical QCM-14 bytes. Non-canonical or invalid manifest bytes
    /// are rejected before a signature is produced.
    pub fn sign_manifest_bytes(
        manifest_bytes: &[u8],
        key_id: &str,
        signing_key: &SigningKey,
    ) -> Result<Self, SignedAttestationError> {
        validate_key_id(key_id)?;
        validate_manifest(manifest_bytes)?;
        if manifest_bytes.len() > MAX_MANIFEST_BYTES {
            return Err(SignedAttestationError::FieldTooLong);
        }

        let input = signature_input(
            PROFILE_VERSION,
            ED25519_ALGORITHM_ID,
            key_id,
            manifest_bytes,
        );
        let signature = signing_key.sign(&input).to_bytes();

        Ok(Self {
            profile_version: PROFILE_VERSION,
            algorithm_id: ED25519_ALGORITHM_ID,
            key_id: key_id.to_owned(),
            manifest_bytes: manifest_bytes.to_vec(),
            signature,
        })
    }

    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// Exact QCM-14 v1 bytes covered by the signature.
    pub fn manifest_bytes(&self) -> &[u8] {
        &self.manifest_bytes
    }

    pub fn manifest(&self) -> Result<PortableCompilationAttestation, SignedAttestationError> {
        PortableCompilationAttestation::from_canonical_bytes(&self.manifest_bytes)
            .map_err(|_| SignedAttestationError::InvalidManifest)
    }

    pub fn signature_bytes(&self) -> &[u8; SIGNATURE_BYTES] {
        &self.signature
    }

    /// Verify cryptographic authenticity only. This does not authorize the
    /// key, establish trusted time, or prove compiler correctness.
    pub fn verify_signature(
        &self,
        public_key_bytes: &[u8; 32],
    ) -> Result<(), SignedAttestationError> {
        let public_key = VerifyingKey::from_bytes(public_key_bytes)
            .map_err(|_| SignedAttestationError::InvalidPublicKey)?;
        let signature = Signature::from_bytes(&self.signature);
        let input = signature_input(
            self.profile_version,
            self.algorithm_id,
            &self.key_id,
            &self.manifest_bytes,
        );
        public_key
            .verify_strict(&input, &signature)
            .map_err(|_| SignedAttestationError::InvalidSignature)
    }

    /// Canonical wrapper bytes: magic, profile, algorithm, UTF-8 key ID,
    /// exact QCM-14 manifest bytes, then a fixed-width Ed25519 signature.
    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        let key_id = self.key_id.as_bytes();
        let mut output = MAGIC.to_vec();
        output.extend_from_slice(&self.profile_version.to_be_bytes());
        output.extend_from_slice(&self.algorithm_id.to_be_bytes());
        output.extend_from_slice(&(key_id.len() as u16).to_be_bytes());
        output.extend_from_slice(key_id);
        output.extend_from_slice(&(self.manifest_bytes.len() as u32).to_be_bytes());
        output.extend_from_slice(&self.manifest_bytes);
        output.extend_from_slice(&self.signature);
        output
    }

    /// Strict parser. Rejects unsupported algorithms, malformed lengths,
    /// invalid inner manifests and any trailing data.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, SignedAttestationError> {
        let mut cursor = Cursor::new(bytes);
        if cursor.read_exact(MAGIC.len())? != MAGIC {
            return Err(SignedAttestationError::InvalidMagic);
        }

        let profile_version = cursor.read_u16()?;
        if profile_version != PROFILE_VERSION {
            return Err(SignedAttestationError::UnsupportedProfileVersion(
                profile_version,
            ));
        }

        let algorithm_id = cursor.read_u16()?;
        if algorithm_id != ED25519_ALGORITHM_ID {
            return Err(SignedAttestationError::UnsupportedAlgorithm(algorithm_id));
        }

        let key_id_length = cursor.read_u16()? as usize;
        if key_id_length == 0 {
            return Err(SignedAttestationError::EmptyField("key_id"));
        }
        if key_id_length > MAX_KEY_ID_BYTES {
            return Err(SignedAttestationError::FieldTooLong);
        }
        let key_id = std::str::from_utf8(cursor.read_exact(key_id_length)?)
            .map_err(|_| SignedAttestationError::InvalidUtf8)?
            .to_owned();
        validate_key_id(&key_id)?;

        let manifest_length = cursor.read_u32()? as usize;
        if manifest_length == 0 {
            return Err(SignedAttestationError::EmptyField("manifest"));
        }
        if manifest_length > MAX_MANIFEST_BYTES {
            return Err(SignedAttestationError::FieldTooLong);
        }
        let manifest_bytes = cursor.read_exact(manifest_length)?.to_vec();
        validate_manifest(&manifest_bytes)?;

        let mut signature = [0u8; SIGNATURE_BYTES];
        signature.copy_from_slice(cursor.read_exact(SIGNATURE_BYTES)?);
        if !cursor.is_finished() {
            return Err(SignedAttestationError::TrailingBytes);
        }

        Ok(Self {
            profile_version,
            algorithm_id,
            key_id,
            manifest_bytes,
            signature,
        })
    }

    /// Evaluate signer authorization independently of signature validity.
    /// Call verify_signature with the matching policy key as a separate step,
    /// or use verify_and_authorize to obtain both results together.
    pub fn authorize(
        &self,
        policy: Option<&TrustPolicy>,
        expected_policy_version: &str,
        required_role: &str,
        evaluation_time_unix: u64,
    ) -> AuthorizationDecision {
        let Some(policy) = policy else {
            return AuthorizationDecision::MissingTrustPolicy;
        };
        if policy.version != expected_policy_version {
            return AuthorizationDecision::PolicyVersionMismatch;
        }
        policy.evaluate(self, required_role, evaluation_time_unix)
    }

    /// Return separate cryptographic and policy outcomes. A caller must
    /// require SignatureStatus::Valid AND AuthorizationDecision::Authorized.
    pub fn verify_and_authorize(
        &self,
        policy: Option<&TrustPolicy>,
        expected_policy_version: &str,
        required_role: &str,
        evaluation_time_unix: u64,
    ) -> VerificationReport {
        let Some(policy) = policy else {
            return VerificationReport {
                signature: SignatureStatus::NotChecked,
                authorization: AuthorizationDecision::MissingTrustPolicy,
            };
        };
        if policy.version != expected_policy_version {
            return VerificationReport {
                signature: SignatureStatus::NotChecked,
                authorization: AuthorizationDecision::PolicyVersionMismatch,
            };
        }
        let Some(entry) = policy.keys.iter().find(|entry| entry.key_id == self.key_id) else {
            return VerificationReport {
                signature: SignatureStatus::NotChecked,
                authorization: AuthorizationDecision::UnknownKey,
            };
        };

        let signature = match self.verify_signature(&entry.public_key) {
            Ok(()) => SignatureStatus::Valid,
            Err(_) => SignatureStatus::Invalid,
        };
        let authorization = policy.evaluate(self, required_role, evaluation_time_unix);
        VerificationReport {
            signature,
            authorization,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureStatus {
    Valid,
    Invalid,
    NotChecked,
}

/// Policy result only. It is deliberately not a cryptographic signature result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorizationDecision {
    Authorized,
    MissingTrustPolicy,
    PolicyVersionMismatch,
    UnknownKey,
    UnauthorizedRole,
    CompilerScopeMismatch,
    NotYetValid,
    Expired,
    Revoked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerificationReport {
    pub signature: SignatureStatus,
    pub authorization: AuthorizationDecision,
}

/// A single explicitly trusted Ed25519 signer entry. Compiler scope is exact
/// package-version matching; wildcard authorization is intentionally absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedSigningKey {
    key_id: String,
    public_key: [u8; 32],
    role: String,
    compiler_package_version: String,
    not_before_unix: u64,
    expires_at_unix: Option<u64>,
    revoked_at_unix: Option<u64>,
}

impl TrustedSigningKey {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key_id: &str,
        public_key: [u8; 32],
        role: &str,
        compiler_package_version: &str,
        not_before_unix: u64,
        expires_at_unix: Option<u64>,
        revoked_at_unix: Option<u64>,
    ) -> Result<Self, SignedAttestationError> {
        validate_key_id(key_id)?;
        validate_nonempty_bounded(role, "role", MAX_KEY_ID_BYTES)?;
        validate_nonempty_bounded(
            compiler_package_version,
            "compiler_package_version",
            MAX_KEY_ID_BYTES,
        )?;
        VerifyingKey::from_bytes(&public_key)
            .map_err(|_| SignedAttestationError::InvalidPublicKey)?;
        if expires_at_unix.is_some_and(|expires| expires <= not_before_unix) {
            return Err(SignedAttestationError::InvalidKeyWindow);
        }
        Ok(Self {
            key_id: key_id.to_owned(),
            public_key,
            role: role.to_owned(),
            compiler_package_version: compiler_package_version.to_owned(),
            not_before_unix,
            expires_at_unix,
            revoked_at_unix,
        })
    }
}

/// Trust policy is always supplied by the verifier; there is no implicit
/// global trust store or fallback policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustPolicy {
    version: String,
    keys: Vec<TrustedSigningKey>,
}

impl TrustPolicy {
    pub fn new(
        version: &str,
        keys: Vec<TrustedSigningKey>,
    ) -> Result<Self, SignedAttestationError> {
        validate_nonempty_bounded(version, "policy_version", MAX_POLICY_VERSION_BYTES)?;
        let mut seen_ids = std::collections::BTreeSet::new();
        let mut seen_public_keys = std::collections::BTreeSet::new();
        for key in &keys {
            if !seen_ids.insert(key.key_id.as_str()) {
                return Err(SignedAttestationError::DuplicateKeyId);
            }
            if !seen_public_keys.insert(key.public_key) {
                return Err(SignedAttestationError::DuplicatePublicKey);
            }
        }
        Ok(Self {
            version: version.to_owned(),
            keys,
        })
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    fn evaluate(
        &self,
        attestation: &SignedPortableCompilationAttestation,
        required_role: &str,
        evaluation_time_unix: u64,
    ) -> AuthorizationDecision {
        let Some(entry) = self
            .keys
            .iter()
            .find(|entry| entry.key_id == attestation.key_id)
        else {
            return AuthorizationDecision::UnknownKey;
        };
        if entry.role != required_role {
            return AuthorizationDecision::UnauthorizedRole;
        }
        let Ok(manifest) = attestation.manifest() else {
            return AuthorizationDecision::CompilerScopeMismatch;
        };
        if entry.compiler_package_version != manifest.compiler_package_version() {
            return AuthorizationDecision::CompilerScopeMismatch;
        }
        if evaluation_time_unix < entry.not_before_unix {
            return AuthorizationDecision::NotYetValid;
        }
        if entry
            .revoked_at_unix
            .is_some_and(|revoked| evaluation_time_unix >= revoked)
        {
            return AuthorizationDecision::Revoked;
        }
        if entry
            .expires_at_unix
            .is_some_and(|expires| evaluation_time_unix >= expires)
        {
            return AuthorizationDecision::Expired;
        }
        AuthorizationDecision::Authorized
    }
}

fn validate_key_id(key_id: &str) -> Result<(), SignedAttestationError> {
    validate_nonempty_bounded(key_id, "key_id", MAX_KEY_ID_BYTES)
}

fn validate_nonempty_bounded(
    value: &str,
    field: &'static str,
    maximum: usize,
) -> Result<(), SignedAttestationError> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(SignedAttestationError::EmptyField(field));
    }
    if value.len() > maximum {
        return Err(SignedAttestationError::FieldTooLong);
    }
    Ok(())
}

fn validate_manifest(bytes: &[u8]) -> Result<(), SignedAttestationError> {
    let manifest = PortableCompilationAttestation::from_canonical_bytes(bytes)
        .map_err(|_: PortableAttestationError| SignedAttestationError::InvalidManifest)?;
    if manifest.to_canonical_bytes() != bytes {
        return Err(SignedAttestationError::InvalidManifest);
    }
    Ok(())
}

fn signature_input(
    profile_version: u16,
    algorithm_id: u16,
    key_id: &str,
    manifest_bytes: &[u8],
) -> Vec<u8> {
    let key_id_bytes = key_id.as_bytes();
    let mut input = SIGNING_DOMAIN.to_vec();
    input.extend_from_slice(&profile_version.to_be_bytes());
    input.extend_from_slice(&algorithm_id.to_be_bytes());
    input.extend_from_slice(&(key_id_bytes.len() as u16).to_be_bytes());
    input.extend_from_slice(key_id_bytes);
    input.extend_from_slice(&(manifest_bytes.len() as u32).to_be_bytes());
    input.extend_from_slice(manifest_bytes);
    input
}

struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn read_exact(&mut self, length: usize) -> Result<&'a [u8], SignedAttestationError> {
        let end = self
            .offset
            .checked_add(length)
            .ok_or(SignedAttestationError::Truncated)?;
        let value = self
            .bytes
            .get(self.offset..end)
            .ok_or(SignedAttestationError::Truncated)?;
        self.offset = end;
        Ok(value)
    }

    fn read_u16(&mut self) -> Result<u16, SignedAttestationError> {
        let bytes = self.read_exact(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn read_u32(&mut self) -> Result<u32, SignedAttestationError> {
        let bytes = self.read_exact(4)?;
        Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn is_finished(&self) -> bool {
        self.offset == self.bytes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compilation::compile_to_envelope;

    fn fixture() -> (PortableCompilationAttestation, SigningKey) {
        let envelope = compile_to_envelope("let shots := 10;", None).unwrap();
        let manifest = PortableCompilationAttestation::from_envelope(&envelope).unwrap();
        let seed = [7u8; 32];
        (manifest, SigningKey::from_bytes(&seed))
    }

    fn policy_for(
        signing_key: &SigningKey,
        key_id: &str,
        role: &str,
        not_before: u64,
        expires: Option<u64>,
        revoked: Option<u64>,
    ) -> TrustPolicy {
        let entry = TrustedSigningKey::new(
            key_id,
            signing_key.verifying_key().to_bytes(),
            role,
            "0.1.0",
            not_before,
            expires,
            revoked,
        )
        .unwrap();
        TrustPolicy::new("policy-v1", vec![entry]).unwrap()
    }

    fn decode_hex<const N: usize>(value: &str) -> [u8; N] {
        assert_eq!(value.len(), N * 2);
        let mut output = [0u8; N];
        for (index, byte) in output.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16).unwrap();
        }
        output
    }

    #[test]
    fn ed25519_implementation_matches_rfc8032_test_vector_one() {
        let seed =
            decode_hex::<32>("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
        let expected_public =
            decode_hex::<32>("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
        let expected_signature = decode_hex::<64>(concat!(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155",
            "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
        ));

        let signing_key = SigningKey::from_bytes(&seed);
        let signature = signing_key.sign(b"");
        let verifying_key = VerifyingKey::from_bytes(&expected_public).unwrap();

        assert_eq!(signing_key.verifying_key().to_bytes(), expected_public);
        assert_eq!(signature.to_bytes(), expected_signature);
        assert!(verifying_key.verify_strict(b"", &signature).is_ok());
    }

    #[test]
    fn signed_wrapper_round_trips_and_verifies_exact_manifest_bytes() {
        let (manifest, key) = fixture();
        let signed =
            SignedPortableCompilationAttestation::sign(&manifest, "compiler-key-01", &key).unwrap();
        let bytes = signed.to_canonical_bytes();
        let decoded = SignedPortableCompilationAttestation::from_canonical_bytes(&bytes).unwrap();

        assert_eq!(decoded, signed);
        assert_eq!(decoded.to_canonical_bytes(), bytes);
        assert_eq!(decoded.manifest_bytes(), manifest.to_canonical_bytes());
        assert!(decoded
            .verify_signature(&key.verifying_key().to_bytes())
            .is_ok());
    }

    #[test]
    fn signature_rejects_wrong_key_and_mutated_payload_or_key_id() {
        let (manifest, key) = fixture();
        let signed =
            SignedPortableCompilationAttestation::sign(&manifest, "compiler-key-01", &key).unwrap();
        let wrong_key = SigningKey::from_bytes(&[8u8; 32]);
        assert_eq!(
            signed.verify_signature(&wrong_key.verifying_key().to_bytes()),
            Err(SignedAttestationError::InvalidSignature)
        );

        let mut changed_signature = signed.clone();
        changed_signature.signature[0] ^= 1;
        assert_eq!(
            changed_signature.verify_signature(&key.verifying_key().to_bytes()),
            Err(SignedAttestationError::InvalidSignature)
        );

        let mut changed_payload = signed.clone();
        let last_manifest_byte = changed_payload.manifest_bytes.len() - 1;
        changed_payload.manifest_bytes[last_manifest_byte] ^= 1;
        assert_eq!(
            changed_payload.verify_signature(&key.verifying_key().to_bytes()),
            Err(SignedAttestationError::InvalidSignature)
        );

        let mut changed_key_id = signed.clone();
        changed_key_id.key_id = "other-key".to_owned();
        assert_eq!(
            changed_key_id.verify_signature(&key.verifying_key().to_bytes()),
            Err(SignedAttestationError::InvalidSignature)
        );
    }

    #[test]
    fn parser_rejects_unknown_versions_algorithms_truncation_and_trailing_bytes() {
        let (manifest, key) = fixture();
        let signed = SignedPortableCompilationAttestation::sign(&manifest, "key-1", &key).unwrap();
        let original = signed.to_canonical_bytes();

        let mut bad_version = original.clone();
        bad_version[MAGIC.len() + 1] = 2;
        assert_eq!(
            SignedPortableCompilationAttestation::from_canonical_bytes(&bad_version),
            Err(SignedAttestationError::UnsupportedProfileVersion(2))
        );

        let mut bad_algorithm = original.clone();
        bad_algorithm[MAGIC.len() + 3] = 2;
        assert_eq!(
            SignedPortableCompilationAttestation::from_canonical_bytes(&bad_algorithm),
            Err(SignedAttestationError::UnsupportedAlgorithm(2))
        );

        let mut trailing = original.clone();
        trailing.push(0);
        assert_eq!(
            SignedPortableCompilationAttestation::from_canonical_bytes(&trailing),
            Err(SignedAttestationError::TrailingBytes)
        );
        assert_eq!(
            SignedPortableCompilationAttestation::from_canonical_bytes(&original[..8]),
            Err(SignedAttestationError::Truncated)
        );
    }

    #[test]
    fn policy_authorization_is_distinct_from_signature_validity() {
        let (manifest, key) = fixture();
        let signed =
            SignedPortableCompilationAttestation::sign(&manifest, "compiler-key-01", &key).unwrap();
        let policy = policy_for(
            &key,
            "compiler-key-01",
            "compiler-release",
            100,
            Some(500),
            None,
        );
        let report =
            signed.verify_and_authorize(Some(&policy), "policy-v1", "compiler-release", 200);
        assert_eq!(report.signature, SignatureStatus::Valid);
        assert_eq!(report.authorization, AuthorizationDecision::Authorized);

        assert_eq!(
            signed.authorize(None, "policy-v1", "compiler-release", 200),
            AuthorizationDecision::MissingTrustPolicy
        );
        assert_eq!(
            signed.authorize(Some(&policy), "policy-v2", "compiler-release", 200),
            AuthorizationDecision::PolicyVersionMismatch
        );
        assert_eq!(
            signed.authorize(Some(&policy), "policy-v1", "other-role", 200),
            AuthorizationDecision::UnauthorizedRole
        );

        let mut tampered = signed.clone();
        tampered.signature[0] ^= 1;
        let tampered_report =
            tampered.verify_and_authorize(Some(&policy), "policy-v1", "compiler-release", 200);
        assert_eq!(tampered_report.signature, SignatureStatus::Invalid);
        assert_eq!(
            tampered_report.authorization,
            AuthorizationDecision::Authorized
        );

        let out_of_scope_key = TrustedSigningKey::new(
            "compiler-key-01",
            key.verifying_key().to_bytes(),
            "compiler-release",
            "0.2.0",
            100,
            None,
            None,
        )
        .unwrap();
        let out_of_scope_policy =
            TrustPolicy::new("policy-v1", vec![out_of_scope_key]).unwrap();
        assert_eq!(
            signed.authorize(
                Some(&out_of_scope_policy),
                "policy-v1",
                "compiler-release",
                200
            ),
            AuthorizationDecision::CompilerScopeMismatch
        );
    }

    #[test]
    fn policy_enforces_activation_expiry_revocation_and_key_identity() {
        let (manifest, key) = fixture();
        let signed =
            SignedPortableCompilationAttestation::sign(&manifest, "compiler-key-01", &key).unwrap();

        let not_yet_valid =
            policy_for(&key, "compiler-key-01", "compiler-release", 300, None, None);
        assert_eq!(
            signed.authorize(Some(&not_yet_valid), "policy-v1", "compiler-release", 200),
            AuthorizationDecision::NotYetValid
        );

        let expired = policy_for(
            &key,
            "compiler-key-01",
            "compiler-release",
            100,
            Some(200),
            None,
        );
        assert_eq!(
            signed.authorize(Some(&expired), "policy-v1", "compiler-release", 200),
            AuthorizationDecision::Expired
        );

        let revoked = policy_for(
            &key,
            "compiler-key-01",
            "compiler-release",
            100,
            None,
            Some(200),
        );
        assert_eq!(
            signed.authorize(Some(&revoked), "policy-v1", "compiler-release", 200),
            AuthorizationDecision::Revoked
        );

        let unknown = policy_for(&key, "different-key", "compiler-release", 100, None, None);
        assert_eq!(
            signed.authorize(Some(&unknown), "policy-v1", "compiler-release", 200),
            AuthorizationDecision::UnknownKey
        );
    }

    #[test]
    fn trust_policy_rejects_duplicate_key_ids_and_invalid_windows() {
        let (manifest, key) = fixture();
        let public = key.verifying_key().to_bytes();
        let first =
            TrustedSigningKey::new("same", public, "role", "0.1.0", 10, None, None).unwrap();
        let second = first.clone();
        assert_eq!(
            TrustPolicy::new("policy-v1", vec![first, second]),
            Err(SignedAttestationError::DuplicateKeyId)
        );
        assert_eq!(
            TrustedSigningKey::new("bad-window", public, "role", "0.1.0", 20, Some(20), None),
            Err(SignedAttestationError::InvalidKeyWindow)
        );

        let first_identity =
            TrustedSigningKey::new("identity-a", public, "role", "0.1.0", 10, None, None)
                .unwrap();
        let second_identity =
            TrustedSigningKey::new("identity-b", public, "role", "0.1.0", 10, None, None)
                .unwrap();
        assert_eq!(
            TrustPolicy::new("policy-v1", vec![first_identity, second_identity]),
            Err(SignedAttestationError::DuplicatePublicKey)
        );
        let _ = manifest;
    }
}
