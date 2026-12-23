use chrono::Utc;
use cyberdyne_domain::certificates::{CertificateDocument, CertificateSigner};
use cyberdyne_domain::learning::{
    CatalogueRepository, Certificate, CourseLinks, Enrollment, LearnerRepository, LearningError,
    LearningModule, ModuleGate, ModuleProgress, derived_percent, gates, next_module,
};
use uuid::Uuid;

/// Enrolling again changes nothing and returns the first enrolment.
pub async fn enroll(
    catalogue: &dyn CatalogueRepository,
    learners: &dyn LearnerRepository,
    user_id: Uuid,
    path_slug: &str,
) -> Result<Enrollment, LearningError> {
    catalogue.path(path_slug).await?;
    let enrollment = Enrollment::new(user_id, path_slug, Utc::now());
    Ok(learners.enroll(enrollment).await?)
}

/// Records what a learner reports. The module need not exist, and for one that bundles courses
/// the report is kept but has no effect.
pub async fn report_progress(
    learners: &dyn LearnerRepository,
    user_id: Uuid,
    module_slug: &str,
    percent: i32,
) -> Result<ModuleProgress, LearningError> {
    let now = Utc::now();
    let reported = learners.progress(user_id).await?;
    let earlier = reported.into_iter().find(|p| p.module_slug == module_slug);
    let progress = match earlier {
        Some(mut progress) => {
            progress.update(percent, now)?;
            progress
        }
        None => ModuleProgress::new(user_id, module_slug, percent, now)?,
    };
    Ok(learners.save_progress(progress).await?)
}

/// What decides how far a learner is along a path.
pub struct Learning<'a> {
    pub catalogue: &'a dyn CatalogueRepository,
    pub learners: &'a dyn LearnerRepository,
    pub courses: &'a dyn CourseLinks,
}

pub struct LearnerState {
    pub enrollments: Vec<Enrollment>,
    pub progress: Vec<ModuleProgress>,
    pub certificates: Vec<Certificate>,
}

pub struct Eligibility {
    pub already_enrolled: bool,
    pub next_module: Option<String>,
    /// Why the learner may not enrol.
    pub obstacle: Option<&'static str>,
}

impl Learning<'_> {
    /// What the learner reported, with modules that bundle courses, started or not, showing the
    /// progress through those instead.
    async fn progress(
        &self,
        user_id: Uuid,
        modules: &[LearningModule],
    ) -> Result<Vec<ModuleProgress>, LearningError> {
        let mut progress = self.learners.progress(user_id).await?;
        let bundles: Vec<_> = modules
            .iter()
            .filter(|module| !module.course_slugs.is_empty())
            .collect();
        if bundles.is_empty() {
            return Ok(progress);
        }
        let percents = self.courses.percents(user_id).await?;
        let now = Utc::now();
        for module in bundles {
            let percent = derived_percent(&module.course_slugs, &percents);
            let derived = ModuleProgress::new(user_id, &module.slug, percent, now)?;
            match progress.iter_mut().find(|p| p.module_slug == module.slug) {
                Some(reported) => *reported = derived,
                None => progress.push(derived),
            }
        }
        Ok(progress)
    }

    pub async fn state(&self, user_id: Uuid) -> Result<LearnerState, LearningError> {
        let modules = self.catalogue.modules("en").await?;
        Ok(LearnerState {
            enrollments: self.learners.enrollments(user_id).await?,
            progress: self.progress(user_id, &modules).await?,
            certificates: self.learners.certificates(user_id).await?,
        })
    }

    pub async fn gates(
        &self,
        user_id: Uuid,
        path_slug: &str,
    ) -> Result<Vec<ModuleGate>, LearningError> {
        let path = self.catalogue.path(path_slug).await?;
        let modules = self.catalogue.modules("en").await?;
        let progress = self.progress(user_id, &modules).await?;
        Ok(gates(&path, &modules, &progress))
    }

    /// Tells what enrolling would mean. Nothing enforces it.
    pub async fn eligibility(
        &self,
        user_id: Uuid,
        path_slug: &str,
    ) -> Result<Eligibility, LearningError> {
        let gates = self.gates(user_id, path_slug).await?;
        let enrollments = self.learners.enrollments(user_id).await?;
        Ok(Eligibility {
            already_enrolled: enrollments.iter().any(|e| e.path_slug == path_slug),
            next_module: next_module(&gates).map(str::to_owned),
            obstacle: gates.is_empty().then_some("path has no resolvable modules"),
        })
    }

    /// Issuing again renews the date and signature. The answer then carries a new id, yet the
    /// stored certificate keeps its first one, as clients have always seen.
    pub async fn issue_certificate(
        &self,
        signer: &dyn CertificateSigner,
        user_id: Uuid,
        path_slug: &str,
    ) -> Result<Certificate, LearningError> {
        let path = self.catalogue.path(path_slug).await?;
        let modules = self.catalogue.modules("en").await?;
        let progress = self.progress(user_id, &modules).await?;
        let certificate = Certificate::issue(user_id, &path, &progress, signer, Utc::now())?;
        self.learners.save_certificate(&certificate).await?;
        Ok(certificate)
    }
}

pub struct Verification {
    pub is_valid: bool,
    /// Absent when no such certificate was issued.
    pub certificate: Option<Certificate>,
}

pub async fn verify_certificate(
    learners: &dyn LearnerRepository,
    signer: &dyn CertificateSigner,
    id: Uuid,
) -> Result<Verification, LearningError> {
    let certificate = learners.certificate(id).await?;
    let is_valid = match &certificate {
        Some(issued) => signer.verify(&issued.verification_hash, &issued.signed_payload)?,
        None => false,
    };
    Ok(Verification {
        is_valid,
        certificate,
    })
}

/// What to print. A path deleted since is named by its slug.
pub async fn certificate_document(
    catalogue: &dyn CatalogueRepository,
    learners: &dyn LearnerRepository,
    id: Uuid,
    site_url: &str,
) -> Result<CertificateDocument, LearningError> {
    let certificate = learners.certificate(id).await?;
    let certificate = certificate.ok_or(LearningError::CertificateNotFound)?;
    let subject = match catalogue.path(&certificate.path_slug).await {
        Ok(path) => path.title,
        Err(LearningError::NotFound { .. }) => certificate.path_slug,
        Err(error) => return Err(error),
    };
    Ok(CertificateDocument {
        certificate_id: id,
        user_id: certificate.user_id,
        issued_at: certificate.issued_at,
        subject,
        verify_url: format!(
            "{}/api/v1/learning/certificates/{id}/verify",
            site_url.trim_end_matches('/')
        ),
    })
}
