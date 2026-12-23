use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, SubsecRound, Utc};
use sha2::{Digest, Sha256};
use strum::{Display, EnumString};
use uuid::Uuid;

use super::{LearningError, LearningPath};
use crate::certificates::CertificateSigner;
use crate::storage::StorageError;
use crate::text::iso_timestamp;

const COMPLETE: i32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum EnrollmentStatus {
    Active,
    Completed,
    Dropped,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Enrollment {
    pub id: Uuid,
    pub user_id: Uuid,
    pub path_slug: String,
    pub started_at: DateTime<Utc>,
    pub status: EnrollmentStatus,
    pub due_at: Option<DateTime<Utc>>,
}

impl Enrollment {
    pub fn new(user_id: Uuid, path_slug: &str, now: DateTime<Utc>) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            path_slug: path_slug.to_owned(),
            started_at: now,
            status: EnrollmentStatus::Active,
            due_at: None,
        }
    }
}

/// `completed_at` is set exactly while `percent` is 100.
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleProgress {
    pub id: Uuid,
    pub user_id: Uuid,
    pub module_slug: String,
    pub percent: i32,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl ModuleProgress {
    pub fn new(
        user_id: Uuid,
        module_slug: &str,
        percent: i32,
        now: DateTime<Utc>,
    ) -> Result<Self, LearningError> {
        let mut progress = Self {
            id: Uuid::new_v4(),
            user_id,
            module_slug: module_slug.to_owned(),
            percent: 0,
            started_at: now,
            completed_at: None,
            updated_at: None,
        };
        progress.update(percent, now)?;
        Ok(progress)
    }

    /// Going back below 100 reopens the module.
    pub fn update(&mut self, percent: i32, now: DateTime<Utc>) -> Result<(), LearningError> {
        if !(0..=COMPLETE).contains(&percent) {
            return Err(LearningError::ProgressOutOfRange(percent));
        }
        self.percent = percent;
        self.updated_at = Some(now);
        self.completed_at = (percent == COMPLETE).then(|| self.completed_at.unwrap_or(now));
        Ok(())
    }

    pub fn is_completed(&self) -> bool {
        self.percent == COMPLETE && self.completed_at.is_some()
    }
}

/// Whether `progress` has the module as complete.
pub(super) fn completed(progress: &[ModuleProgress], module_slug: &str) -> bool {
    let of_module = progress.iter().find(|p| p.module_slug == module_slug);
    of_module.is_some_and(ModuleProgress::is_completed)
}

/// Progress through a module that bundles courses: the mean of theirs, rounded down, so that
/// it is 100 only when all of them are.
pub fn derived_percent(course_slugs: &[String], percents: &HashMap<String, i64>) -> i32 {
    let percent_of = |slug| percents.get(slug).copied().unwrap_or(0).clamp(0, 100);
    let total: i64 = course_slugs.iter().map(percent_of).sum();
    total.checked_div(course_slugs.len() as i64).unwrap_or(0) as i32
}

#[derive(Debug, Clone, PartialEq)]
pub struct Certificate {
    pub id: Uuid,
    pub user_id: Uuid,
    pub path_slug: String,
    pub issued_at: DateTime<Utc>,
    pub verification_hash: String,
    /// The signature of the verification hash.
    pub signed_payload: String,
}

impl Certificate {
    /// Only for a learner who completed every module. A path without modules asks for nothing.
    pub fn issue(
        user_id: Uuid,
        path: &LearningPath,
        progress: &[ModuleProgress],
        signer: &dyn CertificateSigner,
        now: DateTime<Utc>,
    ) -> Result<Self, LearningError> {
        let modules = &path.module_slugs;
        if !modules.iter().all(|slug| completed(progress, slug)) {
            let slug = path.slug.clone();
            return Err(LearningError::CertificateNotEligible { user_id, slug });
        }
        // What is stored must be what was hashed, and the database keeps microseconds.
        let issued_at = now.trunc_subsecs(6);
        let claims = format!(
            "sub={user_id};path={};issued_at={};modules={}",
            path.slug,
            iso_timestamp(&issued_at),
            modules.join(","),
        );
        let verification_hash = hex::encode(Sha256::digest(claims));
        Ok(Self {
            id: Uuid::new_v4(),
            user_id,
            path_slug: path.slug.clone(),
            issued_at,
            signed_payload: signer.sign(&verification_hash)?,
            verification_hash,
        })
    }
}

#[async_trait]
pub trait LearnerRepository: Send + Sync {
    /// Returns the enrolment stored for that learner and path, which is an earlier one when
    /// there is one. Does not check that the path exists.
    async fn enroll(&self, enrollment: Enrollment) -> Result<Enrollment, StorageError>;
    /// Newest first.
    async fn enrollments(&self, user_id: Uuid) -> Result<Vec<Enrollment>, StorageError>;
    /// `None` clears the deadline.
    async fn set_deadline(
        &self,
        user_id: Uuid,
        path_slug: &str,
        due_at: Option<DateTime<Utc>>,
    ) -> Result<Enrollment, LearningError>;

    /// What the learner reported, oldest first, at most once per module.
    async fn progress(&self, user_id: Uuid) -> Result<Vec<ModuleProgress>, StorageError>;
    /// Returns what is stored: the module keeps the id and start of its first report.
    async fn save_progress(&self, progress: ModuleProgress)
    -> Result<ModuleProgress, StorageError>;

    /// Issuing again replaces everything but the id.
    async fn save_certificate(&self, certificate: &Certificate) -> Result<(), StorageError>;
    async fn certificate(&self, id: Uuid) -> Result<Option<Certificate>, StorageError>;
    /// For the paths the learner is enrolled in, newest enrolment first.
    async fn certificates(&self, user_id: Uuid) -> Result<Vec<Certificate>, StorageError>;
}
