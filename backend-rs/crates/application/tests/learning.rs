#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Mutex;

use async_trait::async_trait;
use cyberdyne_application::courses::{Learning, verify_certificate};
use cyberdyne_domain::certificates::{CertificateSigner, SignerUnavailable, VerificationKey};
use cyberdyne_domain::courses::{
    CourseCertificate, CourseCertificateRepository, CourseError, CourseOutline,
    CourseProgressRepository, LessonName, LessonProgress, StartedCourse,
};
use cyberdyne_domain::quizzes::LessonCompleter;
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

const LEARNER: Uuid = Uuid::from_u128(7);

/// One course, `c1`, with lessons 1 and 2.
#[derive(Default)]
struct Store {
    progress: Mutex<Vec<LessonProgress>>,
    certificates: Mutex<Vec<CourseCertificate>>,
}

fn outline() -> CourseOutline {
    let lesson = |n| LessonName {
        id: Uuid::from_u128(n),
        title: format!("L{n}"),
    };
    CourseOutline {
        id: Uuid::from_u128(100),
        slug: "c1".to_owned(),
        lessons: vec![lesson(1), lesson(2)],
    }
}

#[async_trait]
impl CourseProgressRepository for Store {
    async fn outline(&self, slug: &str) -> Result<CourseOutline, CourseError> {
        let course = Some(outline()).filter(|course| course.slug == slug);
        course.ok_or_else(|| CourseError::NotFound(slug.to_owned()))
    }

    async fn outline_of_lesson(&self, id: Uuid) -> Result<Option<CourseOutline>, StorageError> {
        Ok(Some(outline()).filter(|course| course.lessons.iter().any(|l| l.id == id)))
    }

    async fn for_course(&self, _: Uuid, _: Uuid) -> Result<Vec<LessonProgress>, StorageError> {
        Ok(self.progress.lock().unwrap().clone())
    }

    async fn started(&self, _: Uuid) -> Result<Vec<StartedCourse>, StorageError> {
        Ok(Vec::new())
    }

    async fn save(&self, progress: &LessonProgress) -> Result<(), StorageError> {
        let mut rows = self.progress.lock().unwrap();
        rows.retain(|row| row.id != progress.id);
        rows.push(progress.clone());
        Ok(())
    }
}

#[async_trait]
impl CourseCertificateRepository for Store {
    async fn save(
        &self,
        certificate: CourseCertificate,
    ) -> Result<CourseCertificate, StorageError> {
        self.certificates.lock().unwrap().push(certificate.clone());
        Ok(certificate)
    }

    async fn of_learner(
        &self,
        _: Uuid,
        _: &str,
    ) -> Result<Option<CourseCertificate>, StorageError> {
        Ok(self.certificates.lock().unwrap().first().cloned())
    }

    async fn get(&self, id: Uuid) -> Result<Option<CourseCertificate>, StorageError> {
        let issued = self.certificates.lock().unwrap();
        Ok(issued.iter().find(|c| c.id == id).cloned())
    }
}

/// Signs by reversing, or not at all when it has no key.
struct Signer {
    has_key: bool,
}

impl CertificateSigner for Signer {
    fn sign(&self, message: &str) -> Result<String, SignerUnavailable> {
        if self.has_key {
            Ok(message.chars().rev().collect())
        } else {
            Err(SignerUnavailable("no key".to_owned()))
        }
    }

    fn verify(&self, message: &str, signature: &str) -> Result<bool, SignerUnavailable> {
        Ok(self.sign(message)? == signature)
    }

    fn verification_key(&self) -> Result<VerificationKey, SignerUnavailable> {
        Err(SignerUnavailable("no key".to_owned()))
    }
}

fn learning<'a>(store: &'a Store, signer: &'a Signer) -> Learning<'a> {
    Learning {
        progress: store,
        certificates: store,
        signer,
    }
}

#[tokio::test]
async fn completing_the_last_lesson_earns_one_certificate() {
    let (store, signer) = (Store::default(), Signer { has_key: true });
    let learning = learning(&store, &signer);
    let issued = || store.certificates.lock().unwrap().len();

    learning
        .complete_lesson(LEARNER, Uuid::from_u128(1))
        .await
        .unwrap();
    assert_eq!(issued(), 0);
    learning
        .complete_lesson(LEARNER, Uuid::from_u128(2))
        .await
        .unwrap();
    assert_eq!(issued(), 1);

    learning
        .complete_lesson(LEARNER, Uuid::from_u128(2))
        .await
        .unwrap();
    let claimed = learning.claim_certificate(LEARNER, "c1").await.unwrap();
    assert_eq!(issued(), 1, "the first certificate stays");
    assert_eq!(claimed, store.certificates.lock().unwrap()[0]);
    assert_eq!(store.progress.lock().unwrap().len(), 2, "one row a lesson");
}

#[tokio::test]
async fn completing_a_deleted_lesson_is_ignored() {
    let (store, signer) = (Store::default(), Signer { has_key: true });
    let unknown = Uuid::from_u128(9);
    learning(&store, &signer)
        .complete_lesson(LEARNER, unknown)
        .await
        .unwrap();
    assert!(store.progress.lock().unwrap().is_empty());
}

#[tokio::test]
async fn progress_is_recorded_while_the_signer_has_no_key() {
    let (store, signer) = (Store::default(), Signer { has_key: false });
    let learning = learning(&store, &signer);
    let first = learning.set_lesson_progress(LEARNER, "c1", Uuid::from_u128(1), 100);
    assert_eq!(first.await.unwrap().completion.percent(), 50);
    let last = learning.set_lesson_progress(LEARNER, "c1", Uuid::from_u128(2), 100);
    assert!(matches!(last.await, Err(CourseError::Signer(_))));
}

#[tokio::test]
async fn altered_certificates_do_not_verify() {
    let (store, signer) = (Store::default(), Signer { has_key: true });
    let learning = learning(&store, &signer);
    for lesson in [1, 2] {
        learning
            .complete_lesson(LEARNER, Uuid::from_u128(lesson))
            .await
            .unwrap();
    }
    let id = store.certificates.lock().unwrap()[0].id;
    assert!(
        verify_certificate(&store, &signer, id)
            .await
            .unwrap()
            .is_valid
    );

    store.certificates.lock().unwrap()[0].verification_hash = "0".repeat(64);
    let altered = verify_certificate(&store, &signer, id).await.unwrap();
    assert!(!altered.is_valid && altered.certificate.is_some());

    let unknown = verify_certificate(&store, &signer, LEARNER).await.unwrap();
    assert!(!unknown.is_valid && unknown.certificate.is_none());
}
