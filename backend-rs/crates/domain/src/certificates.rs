//! What course and learning-path certificates share: signing, and the printable document.

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// The signer is missing its key material. Only certificate operations fail.
#[derive(Debug, Clone, thiserror::Error)]
#[error("certificate signer unavailable: {0}")]
pub struct SignerUnavailable(pub String);

/// How outsiders can check signatures. The key is absent for a shared-secret scheme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationKey {
    pub algorithm: &'static str,
    pub public_key: Option<String>,
}

pub trait CertificateSigner: Send + Sync {
    fn sign(&self, message: &str) -> Result<String, SignerUnavailable>;
    /// A malformed signature is an invalid one, not an error.
    fn verify(&self, message: &str, signature: &str) -> Result<bool, SignerUnavailable>;
    fn verification_key(&self) -> Result<VerificationKey, SignerUnavailable>;
}

/// Everything printed on a certificate.
#[derive(Debug, Clone, PartialEq)]
pub struct CertificateDocument {
    pub certificate_id: Uuid,
    pub user_id: Uuid,
    pub issued_at: DateTime<Utc>,
    /// The course or learning path completed.
    pub subject: String,
    pub verify_url: String,
}
