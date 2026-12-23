use async_trait::async_trait;
use chrono::Utc;
use cyberdyne_domain::certificates::{CertificateDocument, CertificateSigner};
use cyberdyne_domain::courses::{
    CourseCertificate, CourseCertificateRepository, CourseError, CourseOutline, CourseProgress,
    CourseProgressRepository, CourseRepository, LessonProgress,
};
use cyberdyne_domain::quizzes::LessonCompleter;
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

/// What recording progress needs, because finishing a course earns its certificate.
pub struct Learning<'a> {
    pub progress: &'a dyn CourseProgressRepository,
    pub certificates: &'a dyn CourseCertificateRepository,
    pub signer: &'a dyn CertificateSigner,
}

impl Learning<'_> {
    pub async fn set_lesson_progress(
        &self,
        user_id: Uuid,
        slug: &str,
        lesson_id: Uuid,
        percent: i32,
    ) -> Result<CourseProgress, CourseError> {
        let course = self.progress.outline(slug).await?;
        if !course.lessons.iter().any(|lesson| lesson.id == lesson_id) {
            return Err(CourseError::LessonNotFound);
        }
        self.record(user_id, course, lesson_id, percent).await
    }

    async fn record(
        &self,
        user_id: Uuid,
        course: CourseOutline,
        lesson_id: Uuid,
        percent: i32,
    ) -> Result<CourseProgress, CourseError> {
        let now = Utc::now();
        let mut rows = self.progress.for_course(user_id, course.id).await?;
        let recorded = match rows.iter_mut().find(|row| row.lesson_id == lesson_id) {
            Some(row) => {
                row.update(percent, now)?;
                row.clone()
            }
            None => {
                let row = LessonProgress::new(user_id, course.id, lesson_id, percent, now)?;
                rows.push(row.clone());
                row
            }
        };
        self.progress.save(&recorded).await?;
        let progress = CourseProgress::new(course, &rows);
        if progress.completion.is_complete() {
            self.certify(user_id, &progress).await?;
        }
        Ok(progress)
    }

    /// Issues the certificate, or returns the one issued before.
    pub async fn claim_certificate(
        &self,
        user_id: Uuid,
        slug: &str,
    ) -> Result<CourseCertificate, CourseError> {
        let progress = course_progress(self.progress, user_id, slug).await?;
        self.certify(user_id, &progress).await
    }

    async fn certify(
        &self,
        user_id: Uuid,
        progress: &CourseProgress,
    ) -> Result<CourseCertificate, CourseError> {
        let issued = self.certificates.of_learner(user_id, &progress.slug);
        if let Some(issued) = issued.await? {
            return Ok(issued);
        }
        let certificate = CourseCertificate::issue(user_id, progress, self.signer, Utc::now())?;
        Ok(self.certificates.save(certificate).await?)
    }
}

#[async_trait]
impl LessonCompleter for Learning<'_> {
    /// A lesson that no longer exists is ignored.
    async fn complete_lesson(&self, user_id: Uuid, lesson_id: Uuid) -> Result<(), StorageError> {
        let Some(course) = self.progress.outline_of_lesson(lesson_id).await? else {
            return Ok(());
        };
        match self.record(user_id, course, lesson_id, 100).await {
            Ok(_) => Ok(()),
            Err(CourseError::Storage(error)) => Err(error),
            Err(error) => Err(StorageError::new(error)),
        }
    }
}

pub async fn course_progress(
    progress: &dyn CourseProgressRepository,
    user_id: Uuid,
    slug: &str,
) -> Result<CourseProgress, CourseError> {
    let course = progress.outline(slug).await?;
    let rows = progress.for_course(user_id, course.id).await?;
    Ok(CourseProgress::new(course, &rows))
}

pub struct Verification {
    pub is_valid: bool,
    /// Absent when no such certificate was issued.
    pub certificate: Option<CourseCertificate>,
}

pub async fn verify_certificate(
    certificates: &dyn CourseCertificateRepository,
    signer: &dyn CertificateSigner,
    id: Uuid,
) -> Result<Verification, CourseError> {
    let certificate = certificates.get(id).await?;
    let is_valid = match &certificate {
        Some(issued) => signer.verify(&issued.verification_hash, &issued.signed_payload)?,
        None => false,
    };
    Ok(Verification {
        is_valid,
        certificate,
    })
}

/// What to print. A course deleted since is named by its slug.
pub async fn certificate_document(
    certificates: &dyn CourseCertificateRepository,
    courses: &dyn CourseRepository,
    id: Uuid,
    site_url: &str,
) -> Result<CertificateDocument, CourseError> {
    let certificate = certificates.get(id).await?;
    let certificate = certificate.ok_or(CourseError::CertificateNotFound)?;
    let title = courses.title(&certificate.course_slug).await?;
    Ok(CertificateDocument {
        certificate_id: id,
        user_id: certificate.user_id,
        issued_at: certificate.issued_at,
        subject: title.unwrap_or(certificate.course_slug),
        verify_url: format!(
            "{}/api/v1/courses/certificates/{id}/verify",
            site_url.trim_end_matches('/')
        ),
    })
}
