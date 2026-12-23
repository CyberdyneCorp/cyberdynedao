use async_trait::async_trait;
use chrono::{DateTime, SecondsFormat, SubsecRound, Utc};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{CourseError, CourseProgress};
use crate::certificates::CertificateSigner;
use crate::storage::StorageError;

#[derive(Debug, Clone, PartialEq)]
pub struct CourseCertificate {
    pub id: Uuid,
    pub user_id: Uuid,
    pub course_slug: String,
    pub issued_at: DateTime<Utc>,
    pub verification_hash: String,
    /// The signature of the verification hash.
    pub signed_payload: String,
}

impl CourseCertificate {
    /// Only for a learner who completed every lesson.
    pub fn issue(
        user_id: Uuid,
        progress: &CourseProgress,
        signer: &dyn CertificateSigner,
        now: DateTime<Utc>,
    ) -> Result<Self, CourseError> {
        if !progress.completion.is_complete() {
            return Err(CourseError::CertificateNotEligible {
                user_id,
                slug: progress.slug.clone(),
            });
        }
        // What is stored must be what was hashed, and the database keeps microseconds.
        let issued_at = now.trunc_subsecs(6);
        let verification_hash = hex::encode(Sha256::digest(claims(user_id, progress, issued_at)));
        Ok(Self {
            id: Uuid::new_v4(),
            user_id,
            course_slug: progress.slug.clone(),
            issued_at,
            signed_payload: signer.sign(&verification_hash)?,
            verification_hash,
        })
    }
}

fn claims(user_id: Uuid, progress: &CourseProgress, issued_at: DateTime<Utc>) -> String {
    let precision = match issued_at.timestamp_subsec_micros() {
        0 => SecondsFormat::Secs,
        _ => SecondsFormat::Micros,
    };
    let mut lessons: Vec<_> = progress.lessons.iter().map(|l| l.lesson.id).collect();
    lessons.sort_unstable();
    let lessons: Vec<_> = lessons.iter().map(Uuid::to_string).collect();
    format!(
        "sub={user_id};course={};issued_at={};lessons={}",
        progress.slug,
        issued_at.to_rfc3339_opts(precision, false),
        lessons.join(","),
    )
}

#[async_trait]
pub trait CourseCertificateRepository: Send + Sync {
    /// Returns the certificate stored for that learner and course, which is an earlier one when
    /// two requests race.
    async fn save(&self, certificate: CourseCertificate)
    -> Result<CourseCertificate, StorageError>;
    async fn of_learner(
        &self,
        user_id: Uuid,
        course_slug: &str,
    ) -> Result<Option<CourseCertificate>, StorageError>;
    async fn get(&self, id: Uuid) -> Result<Option<CourseCertificate>, StorageError>;
}
