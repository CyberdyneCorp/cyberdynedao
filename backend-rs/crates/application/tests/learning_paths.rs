#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_application::learning::{self as use_cases, Learning};
use cyberdyne_domain::certificates::{CertificateSigner, SignerUnavailable, VerificationKey};
use cyberdyne_domain::learning::{
    CatalogueRepository, Certificate, CourseLinks, Enrollment, EntryKind, EntryTranslation,
    LearnerRepository, LearningError, LearningModule, LearningPath, LinkedCourse, ModuleChanges,
    ModuleProgress, PathChanges,
};
use cyberdyne_domain::storage::StorageError;
use uuid::Uuid;

const LEARNER: Uuid = Uuid::from_u128(7);

#[derive(Default)]
struct Store {
    modules: Mutex<Vec<LearningModule>>,
    paths: Mutex<Vec<LearningPath>>,
    translations: Mutex<Vec<(EntryKind, String, EntryTranslation)>>,
    enrollments: Mutex<Vec<Enrollment>>,
    progress: Mutex<Vec<ModuleProgress>>,
    certificates: Mutex<Vec<Certificate>>,
    /// Published courses, with the learner's progress in percent.
    courses: HashMap<String, i64>,
}

#[async_trait]
impl CatalogueRepository for Store {
    async fn modules(&self, _: &str) -> Result<Vec<LearningModule>, StorageError> {
        Ok(self.modules.lock().unwrap().clone())
    }

    async fn paths(&self, _: &str) -> Result<Vec<LearningPath>, StorageError> {
        Ok(self.paths.lock().unwrap().clone())
    }

    async fn path(&self, slug: &str) -> Result<LearningPath, LearningError> {
        let paths = self.paths.lock().unwrap();
        let found = paths.iter().find(|path| path.slug == slug).cloned();
        found.ok_or_else(|| LearningError::not_found(EntryKind::Path, slug))
    }

    async fn create_module(&self, module: &LearningModule) -> Result<(), LearningError> {
        self.modules.lock().unwrap().push(module.clone());
        Ok(())
    }

    async fn create_path(&self, path: &LearningPath) -> Result<(), LearningError> {
        self.paths.lock().unwrap().push(path.clone());
        Ok(())
    }

    async fn update_module(
        &self,
        slug: &str,
        _: ModuleChanges,
    ) -> Result<LearningModule, LearningError> {
        Err(LearningError::not_found(EntryKind::Module, slug))
    }

    async fn update_path(
        &self,
        slug: &str,
        changes: PathChanges,
    ) -> Result<LearningPath, LearningError> {
        let mut paths = self.paths.lock().unwrap();
        let path = paths.iter_mut().find(|path| path.slug == slug);
        let path = path.ok_or_else(|| LearningError::not_found(EntryKind::Path, slug))?;
        if let Some(modules) = changes.module_slugs {
            path.module_slugs = modules;
        }
        Ok(path.clone())
    }

    async fn delete(&self, _: EntryKind, _: &str) -> Result<(), LearningError> {
        unimplemented!("not used")
    }

    async fn translations(
        &self,
        _: EntryKind,
        _: &str,
    ) -> Result<Vec<EntryTranslation>, LearningError> {
        unimplemented!("not used")
    }

    async fn save_translation(
        &self,
        kind: EntryKind,
        slug: &str,
        translation: &EntryTranslation,
    ) -> Result<(), LearningError> {
        let saved = (kind, slug.to_owned(), translation.clone());
        self.translations.lock().unwrap().push(saved);
        Ok(())
    }

    async fn delete_translation(
        &self,
        _: EntryKind,
        _: &str,
        _: &str,
    ) -> Result<(), LearningError> {
        unimplemented!("not used")
    }
}

#[async_trait]
impl LearnerRepository for Store {
    async fn enroll(&self, enrollment: Enrollment) -> Result<Enrollment, StorageError> {
        let mut enrollments = self.enrollments.lock().unwrap();
        let same = |e: &&Enrollment| {
            (e.user_id, &e.path_slug) == (enrollment.user_id, &enrollment.path_slug)
        };
        if let Some(earlier) = enrollments.iter().find(same) {
            return Ok(earlier.clone());
        }
        enrollments.push(enrollment.clone());
        Ok(enrollment)
    }

    async fn enrollments(&self, user_id: Uuid) -> Result<Vec<Enrollment>, StorageError> {
        let enrollments = self.enrollments.lock().unwrap();
        let theirs = enrollments.iter().filter(|e| e.user_id == user_id);
        Ok(theirs.cloned().collect())
    }

    async fn set_deadline(
        &self,
        _: Uuid,
        _: &str,
        _: Option<DateTime<Utc>>,
    ) -> Result<Enrollment, LearningError> {
        unimplemented!("not used")
    }

    async fn progress(&self, user_id: Uuid) -> Result<Vec<ModuleProgress>, StorageError> {
        let progress = self.progress.lock().unwrap();
        let theirs = progress.iter().filter(|p| p.user_id == user_id);
        Ok(theirs.cloned().collect())
    }

    async fn save_progress(
        &self,
        progress: ModuleProgress,
    ) -> Result<ModuleProgress, StorageError> {
        let mut rows = self.progress.lock().unwrap();
        rows.retain(|row| row.id != progress.id);
        rows.push(progress.clone());
        Ok(progress)
    }

    async fn save_certificate(&self, certificate: &Certificate) -> Result<(), StorageError> {
        self.certificates.lock().unwrap().push(certificate.clone());
        Ok(())
    }

    async fn certificate(&self, id: Uuid) -> Result<Option<Certificate>, StorageError> {
        let issued = self.certificates.lock().unwrap();
        Ok(issued.iter().find(|c| c.id == id).cloned())
    }

    async fn certificates(&self, _: Uuid) -> Result<Vec<Certificate>, StorageError> {
        Ok(self.certificates.lock().unwrap().clone())
    }
}

#[async_trait]
impl CourseLinks for Store {
    async fn slugs(&self) -> Result<HashSet<String>, StorageError> {
        Ok(self.courses.keys().cloned().collect())
    }

    async fn cards(&self, _: &str) -> Result<HashMap<String, LinkedCourse>, StorageError> {
        let card = |slug: &String| {
            let card = LinkedCourse {
                slug: slug.clone(),
                title: slug.to_uppercase(),
                level: "Beginner".to_owned(),
            };
            (slug.clone(), card)
        };
        Ok(self.courses.keys().map(card).collect())
    }

    async fn percents(&self, _: Uuid) -> Result<HashMap<String, i64>, StorageError> {
        Ok(self.courses.clone())
    }
}

/// Signs by prefixing.
struct Signer;

impl CertificateSigner for Signer {
    fn sign(&self, message: &str) -> Result<String, SignerUnavailable> {
        Ok(format!("sig:{message}"))
    }

    fn verify(&self, message: &str, signature: &str) -> Result<bool, SignerUnavailable> {
        Ok(self.sign(message)? == signature)
    }

    fn verification_key(&self) -> Result<VerificationKey, SignerUnavailable> {
        unimplemented!("not used")
    }
}

fn slugs(slugs: &[&str]) -> Vec<String> {
    slugs.iter().map(|slug| (*slug).to_owned()).collect()
}

fn module(slug: &str, course_slugs: &[&str]) -> LearningModule {
    LearningModule {
        slug: slug.to_owned(),
        title: slug.to_owned(),
        level: "Beginner".to_owned(),
        course_slugs: slugs(course_slugs),
        ..LearningModule::default()
    }
}

fn path(slug: &str, module_slugs: &[&str]) -> LearningPath {
    LearningPath {
        slug: slug.to_owned(),
        title: format!("Path {slug}"),
        module_slugs: slugs(module_slugs),
        ..LearningPath::default()
    }
}

/// Path `p1` over modules `m1` and `m2`, and path `eng` over `bundle`, which needs both courses.
fn store(c1: i64, c2: i64) -> Store {
    let modules = vec![
        module("m1", &[]),
        module("m2", &[]),
        module("bundle", &["c1", "c2"]),
    ];
    let paths = vec![
        path("p1", &["m1", "m2"]),
        path("eng", &["bundle"]),
        path("empty", &[]),
    ];
    Store {
        modules: Mutex::new(modules),
        paths: Mutex::new(paths),
        courses: [("c1".to_owned(), c1), ("c2".to_owned(), c2)].into(),
        ..Store::default()
    }
}

fn learning(store: &Store) -> Learning<'_> {
    Learning {
        catalogue: store,
        learners: store,
        courses: store,
    }
}

async fn report(store: &Store, module_slug: &str, percent: i32) -> ModuleProgress {
    let reported = use_cases::report_progress(store, LEARNER, module_slug, percent);
    reported.await.unwrap()
}

fn is_missing_path(error: &LearningError) -> bool {
    matches!(
        error,
        LearningError::NotFound {
            kind: EntryKind::Path,
            ..
        }
    )
}

#[tokio::test]
async fn enrolling_twice_keeps_the_first_enrolment() {
    let store = store(0, 0);
    let first = use_cases::enroll(&store, &store, LEARNER, "p1");
    let first = first.await.unwrap();
    assert_eq!((first.user_id, first.path_slug.as_str()), (LEARNER, "p1"));
    let second = use_cases::enroll(&store, &store, LEARNER, "p1");
    assert_eq!(second.await.unwrap().id, first.id);
    assert_eq!(store.enrollments.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn enrolling_needs_an_existing_path() {
    let store = store(0, 0);
    let refused = use_cases::enroll(&store, &store, LEARNER, "missing");
    let refused = refused.await.unwrap_err();
    assert_eq!(refused.to_string(), "no learning path with slug='missing'");
    assert!(store.enrollments.lock().unwrap().is_empty());
}

#[tokio::test]
async fn reports_of_one_module_update_one_record() {
    let store = store(0, 0);
    let first = report(&store, "m1", 30).await;
    let second = report(&store, "m1", 80).await;
    assert_eq!((second.id, second.started_at), (first.id, first.started_at));
    assert_eq!(second.percent, 80);
    assert!(report(&store, "m1", 100).await.is_completed());
    assert_eq!(store.progress.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn the_state_shows_course_progress_in_place_of_reports() {
    let half = store(100, 40);
    report(&half, "bundle", 100).await;
    report(&half, "m1", 60).await;
    use_cases::enroll(&half, &half, LEARNER, "p1")
        .await
        .unwrap();
    let state = learning(&half).state(LEARNER).await.unwrap();
    let progress: Vec<_> = state
        .progress
        .iter()
        .map(|p| (p.module_slug.as_str(), p.percent))
        .collect();
    assert_eq!(progress, [("bundle", 70), ("m1", 60)]);
    assert_eq!(state.enrollments.len(), 1);
    assert!(state.certificates.is_empty());

    let started = store(100, 100);
    let state = learning(&started).state(LEARNER).await.unwrap();
    assert!(state.progress[0].is_completed(), "shown even if unreported");
}

#[tokio::test]
async fn gates_open_with_course_progress() {
    for (percent, completed) in [(100, true), (40, false)] {
        let store = store(100, percent);
        let gates = learning(&store).gates(LEARNER, "eng").await.unwrap();
        assert_eq!(gates[0].completed, completed);
    }
    let store = store(0, 0);
    let gates = learning(&store).gates(LEARNER, "p1").await.unwrap();
    let slugs: Vec<_> = gates.iter().map(|gate| gate.module_slug.as_str()).collect();
    assert_eq!(slugs, ["m1", "m2"]);
    let missing = learning(&store).gates(LEARNER, "nope").await.unwrap_err();
    assert!(is_missing_path(&missing));
}

#[tokio::test]
async fn eligibility_tells_the_next_module_and_any_obstacle() {
    let store = store(100, 100);
    let check = async |slug| learning(&store).eligibility(LEARNER, slug).await.unwrap();

    let fresh = check("p1").await;
    assert_eq!(fresh.obstacle, None);
    assert!(!fresh.already_enrolled);
    assert_eq!(fresh.next_module.as_deref(), Some("m1"));

    use_cases::enroll(&store, &store, LEARNER, "p1")
        .await
        .unwrap();
    assert!(check("p1").await.already_enrolled);

    let finished = check("eng").await;
    assert_eq!((finished.obstacle, finished.next_module), (None, None));

    let empty = check("empty").await;
    assert_eq!(empty.obstacle, Some("path has no resolvable modules"));
    assert_eq!(empty.next_module, None);
}

#[tokio::test]
async fn a_certificate_is_issued_once_every_module_is_complete() {
    let store = store(100, 99);
    let issue = async |slug| {
        let learning = learning(&store);
        learning.issue_certificate(&Signer, LEARNER, slug).await
    };
    report(&store, "m1", 100).await;
    report(&store, "m2", 50).await;
    let refused = issue("p1").await.unwrap_err();
    assert!(matches!(
        refused,
        LearningError::CertificateNotEligible { .. }
    ));
    report(&store, "bundle", 100).await;
    assert!(
        issue("eng").await.is_err(),
        "reports do not replace courses"
    );
    assert!(is_missing_path(&issue("missing").await.unwrap_err()));
    assert!(store.certificates.lock().unwrap().is_empty());

    report(&store, "m2", 100).await;
    let certificate = issue("p1").await.unwrap();
    assert_eq!(certificate.user_id, LEARNER);
    assert_eq!(*store.certificates.lock().unwrap(), [certificate]);
}

fn issued(signed_payload: &str) -> Certificate {
    Certificate {
        id: Uuid::from_u128(1),
        user_id: LEARNER,
        path_slug: "p1".to_owned(),
        issued_at: "2026-01-01T00:00:00Z".parse().unwrap(),
        verification_hash: "abc123".to_owned(),
        signed_payload: signed_payload.to_owned(),
    }
}

#[tokio::test]
async fn verifying_checks_the_signature_and_returns_the_claims() {
    for (signature, is_valid) in [("sig:abc123", true), ("sig:WRONG", false)] {
        let store = store(0, 0);
        store.certificates.lock().unwrap().push(issued(signature));
        let checked = use_cases::verify_certificate(&store, &Signer, Uuid::from_u128(1));
        let checked = checked.await.unwrap();
        assert_eq!(checked.is_valid, is_valid);
        assert_eq!(checked.certificate, Some(issued(signature)));
    }
    let unknown = use_cases::verify_certificate(&store(0, 0), &Signer, Uuid::from_u128(2))
        .await
        .unwrap();
    assert!(!unknown.is_valid && unknown.certificate.is_none());
}

#[tokio::test]
async fn the_printed_certificate_names_the_path_and_where_to_verify_it() {
    let store = store(0, 0);
    store.certificates.lock().unwrap().push(issued("sig"));
    let id = Uuid::from_u128(1);
    let print =
        async |id| use_cases::certificate_document(&store, &store, id, "https://x.test/").await;
    let document = print(id).await.unwrap();
    assert_eq!(document.subject, "Path p1");
    assert_eq!(
        document.verify_url,
        format!("https://x.test/api/v1/learning/certificates/{id}/verify")
    );

    store.paths.lock().unwrap().clear();
    assert_eq!(print(id).await.unwrap().subject, "p1", "the path is gone");

    let missing = print(Uuid::from_u128(2)).await.unwrap_err();
    assert!(matches!(missing, LearningError::CertificateNotFound));
}

#[tokio::test]
async fn modules_may_only_link_published_courses() {
    let store = store(0, 0);
    let linking = |course_slugs| LearningModule {
        slug: String::new(),
        title: "Foundations".to_owned(),
        ..module("", course_slugs)
    };
    let created = use_cases::create_module(&store, &store, linking(&["c1"]));
    let created = created.await.unwrap();
    assert_eq!(
        (created.slug.as_str(), created.course_slugs),
        ("foundations", slugs(&["c1"]))
    );

    let count = store.modules.lock().unwrap().len();
    let refused = use_cases::create_module(&store, &store, linking(&["c1", "g1", "g2"]));
    assert_eq!(
        refused.await.unwrap_err().to_string(),
        "module references unknown course slug(s): g1, g2"
    );
    assert_eq!(store.modules.lock().unwrap().len(), count);

    let changes = ModuleChanges {
        course_slugs: Some(slugs(&["ghost"])),
        ..ModuleChanges::default()
    };
    // The courses are checked before the module.
    let refused = use_cases::update_module(&store, &store, "nope", changes);
    assert!(matches!(refused.await, Err(LearningError::Invalid(_))));
}

#[tokio::test]
async fn levels_are_checked_when_they_change() {
    let store = store(0, 0);
    let changes = ModuleChanges {
        level: Some("Expert".to_owned()),
        ..ModuleChanges::default()
    };
    let refused = use_cases::update_module(&store, &store, "m1", changes);
    assert!(matches!(refused.await, Err(LearningError::Invalid(_))));
}

#[tokio::test]
async fn paths_may_only_use_existing_modules() {
    let store = store(0, 0);
    let refused = use_cases::create_path(&store, path("new", &["m1", "ghost", "boo"]));
    assert_eq!(
        refused.await.unwrap_err().to_string(),
        "path references unknown module slug(s): ghost, boo"
    );
    assert_eq!(store.paths.lock().unwrap().len(), 3);
    let created = use_cases::create_path(&store, path("new", &["m2", "m1"]));
    assert_eq!(created.await.unwrap().module_slugs, slugs(&["m2", "m1"]));

    let order = |modules| PathChanges {
        module_slugs: Some(slugs(modules)),
        ..PathChanges::default()
    };
    let refused = use_cases::update_path(&store, "p1", order(&["ghost"]));
    assert!(matches!(refused.await, Err(LearningError::Invalid(_))));
    let moved = use_cases::update_path(&store, "p1", order(&["m2", "m1"]));
    assert_eq!(moved.await.unwrap().module_slugs, slugs(&["m2", "m1"]));
}

#[tokio::test]
async fn translations_are_for_supported_languages_other_than_english() {
    let store = store(0, 0);
    let translation = |language: &str| EntryTranslation {
        language: language.to_owned(),
        title: "T".to_owned(),
        description: String::new(),
    };
    for language in ["en", "de", "", "ES"] {
        let kind = EntryKind::Module;
        let text = translation(language);
        let refused = use_cases::save_translation(&store, kind, "m1", &text);
        let expected = format!("language must be one of pt-BR, es, fr (got '{language}')");
        assert_eq!(refused.await.unwrap_err().to_string(), expected);
        let refused = use_cases::delete_translation(&store, kind, "m1", language);
        assert_eq!(refused.await.unwrap_err().to_string(), expected);
    }
    for language in ["pt-BR", "es", "fr"] {
        let text = translation(language);
        use_cases::save_translation(&store, EntryKind::Path, "p1", &text)
            .await
            .unwrap();
    }
    assert_eq!(store.translations.lock().unwrap().len(), 3);
}

#[tokio::test]
async fn modules_show_their_published_courses_in_order() {
    let store = store(0, 0);
    let modules = [module("m", &["c2", "draft", "c1"])];
    let cards = use_cases::course_cards(&store, &modules, "en")
        .await
        .unwrap();
    let shown = use_cases::linked_courses(&modules[0], &cards);
    let titles: Vec<_> = shown.iter().map(|course| course.title.as_str()).collect();
    assert_eq!(titles, ["C2", "C1"]);
}
