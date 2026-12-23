#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::HashMap;
use std::sync::Mutex;

use chrono::{DateTime, TimeDelta, Utc};
use cyberdyne_domain::certificates::{CertificateSigner, SignerUnavailable, VerificationKey};
use cyberdyne_domain::learning::{
    Certificate, Enrollment, EnrollmentStatus, LearningError, LearningModule, LearningPath, Lock,
    ModuleGate, ModuleProgress, derived_percent, gates, next_module,
};
use uuid::Uuid;

const LEARNER: Uuid = Uuid::from_u128(7);

fn now() -> DateTime<Utc> {
    "2026-01-01T00:00:00.123456Z".parse().unwrap()
}

fn slugs(slugs: &[&str]) -> Vec<String> {
    slugs.iter().map(|slug| (*slug).to_owned()).collect()
}

fn path(module_slugs: &[&str]) -> LearningPath {
    LearningPath {
        slug: "p1".to_owned(),
        title: "Path".to_owned(),
        module_slugs: slugs(module_slugs),
        ..LearningPath::default()
    }
}

fn module(slug: &str, level: &str) -> LearningModule {
    LearningModule {
        slug: slug.to_owned(),
        title: slug.to_owned(),
        level: level.to_owned(),
        ..LearningModule::default()
    }
}

fn modules() -> Vec<LearningModule> {
    vec![
        module("b1", "Beginner"),
        module("b2", "Beginner"),
        module("i1", "Intermediate"),
        module("odd", "Expert"),
    ]
}

fn progress(module_slug: &str, percent: i32) -> ModuleProgress {
    ModuleProgress::new(LEARNER, module_slug, percent, now()).unwrap()
}

fn done(module_slugs: &[&str]) -> Vec<ModuleProgress> {
    module_slugs
        .iter()
        .map(|slug| progress(slug, 100))
        .collect()
}

/// `slug` for an open module, `slug<blocker:reason` for a locked one.
fn summary(gates: &[ModuleGate]) -> Vec<String> {
    let line = |gate: &ModuleGate| match &gate.lock {
        Some(Lock { blocked_by, reason }) => format!("{}<{blocked_by}:{reason}", gate.module_slug),
        None => gate.module_slug.clone(),
    };
    gates.iter().map(line).collect()
}

fn summary_of(module_slugs: &[&str], completed: &[&str]) -> Vec<String> {
    summary(&gates(&path(module_slugs), &modules(), &done(completed)))
}

/// Remembers what it signed.
#[derive(Default)]
struct Signer(Mutex<Vec<String>>);

impl CertificateSigner for Signer {
    fn sign(&self, message: &str) -> Result<String, SignerUnavailable> {
        self.0.lock().unwrap().push(message.to_owned());
        Ok(format!("sig:{}", &message[..8]))
    }

    fn verify(&self, _: &str, _: &str) -> Result<bool, SignerUnavailable> {
        unimplemented!("not used")
    }

    fn verification_key(&self) -> Result<VerificationKey, SignerUnavailable> {
        unimplemented!("not used")
    }
}

#[test]
fn an_enrolment_starts_active_without_a_deadline() {
    let enrollment = Enrollment::new(LEARNER, "p1", now());
    assert_eq!(enrollment.status, EnrollmentStatus::Active);
    assert_eq!(enrollment.status.to_string(), "active");
    assert_eq!((enrollment.started_at, enrollment.due_at), (now(), None));
}

#[test]
fn progress_is_complete_only_at_100() {
    let none = progress("m1", 0);
    assert_eq!((none.percent, none.completed_at), (0, None));
    let all = progress("m1", 100);
    assert!(all.is_completed());
    assert_eq!(all.completed_at, Some(now()));
}

#[test]
fn progress_completes_and_reopens() {
    let mut progress = progress("m1", 0);
    let later = now() + TimeDelta::days(1);
    progress.update(100, later).unwrap();
    assert_eq!(progress.completed_at, Some(later));
    progress.update(100, later + TimeDelta::days(1)).unwrap();
    assert_eq!(progress.completed_at, Some(later), "the first time counts");
    progress.update(50, later).unwrap();
    assert!(!progress.is_completed());
    assert_eq!(progress.completed_at, None);
    assert_eq!(progress.started_at, now());
}

#[test]
fn progress_outside_0_to_100_is_refused() {
    for percent in [-1, 101, 200] {
        let refused = ModuleProgress::new(LEARNER, "m1", percent, now()).unwrap_err();
        let expected = format!("percent must be 0..100, got {percent}");
        assert_eq!(refused.to_string(), expected);
        assert!(progress("m1", 10).update(percent, now()).is_err());
    }
}

#[test]
fn a_bundle_is_complete_only_when_every_course_is() {
    let percents = |courses: &[(&str, i64)]| -> HashMap<String, i64> {
        let courses = courses.iter();
        courses.map(|(slug, p)| ((*slug).to_owned(), *p)).collect()
    };
    let both = slugs(&["c1", "c2"]);
    for (courses, expected) in [
        (percents(&[("c1", 100), ("c2", 100)]), 100),
        (percents(&[("c1", 100), ("c2", 99)]), 99),
        (percents(&[("c1", 100)]), 50),
        (percents(&[("c1", 33)]), 16),
        (percents(&[("c1", 300), ("c2", -5)]), 50),
        (percents(&[]), 0),
    ] {
        assert_eq!(derived_percent(&both, &courses), expected, "{courses:?}");
    }
    assert_eq!(derived_percent(&[], &percents(&[])), 0);
}

#[test]
fn only_the_first_module_is_open_to_a_newcomer() {
    let gates = gates(&path(&["b1", "b2", "i1"]), &modules(), &[]);
    assert_eq!(
        summary(&gates),
        ["b1", "b2<b1:sequential", "i1<b1:level"],
        "in declared order"
    );
    let positions: Vec<_> = gates.iter().map(|gate| gate.position).collect();
    assert_eq!(positions, [0, 1, 2]);
}

#[test]
fn completing_a_module_opens_the_next() {
    let path = ["b1", "b2", "i1"];
    assert_eq!(summary_of(&path, &["b1"]), ["b1", "b2", "i1<b2:level"]);
    assert_eq!(summary_of(&path, &["b1", "b2"]), ["b1", "b2", "i1"]);
}

#[test]
fn completing_a_later_module_does_not_open_those_before_it() {
    let path = path(&["b1", "b2", "i1"]);
    let gates = gates(&path, &modules(), &done(&["b2", "i1"]));
    assert_eq!(summary(&gates), ["b1", "b2<b1:sequential", "i1<b1:level"]);
    assert!(gates[1].completed && gates[2].completed);
}

#[test]
fn lower_levels_come_first_wherever_they_are_declared() {
    assert_eq!(summary_of(&["i1", "b1"], &[]), ["i1<b1:level", "b1"]);
    assert_eq!(
        summary_of(&["odd", "i1", "b1"], &["b1"]),
        ["odd<i1:level", "i1", "b1"],
        "an unknown level comes last"
    );
}

#[test]
fn modules_that_no_longer_exist_are_skipped() {
    let gates = gates(&path(&["b1", "ghost", "b2"]), &modules(), &[]);
    assert_eq!(summary(&gates), ["b1", "b2<b1:sequential"]);
    assert_eq!(gates[1].position, 2, "positions are those declared");
}

#[test]
fn a_module_declared_twice_has_the_gate_of_its_last_turn() {
    // Odd, but what clients have always been told.
    assert_eq!(
        summary_of(&["b1", "b1"], &[]),
        ["b1<b1:sequential", "b1<b1:sequential"]
    );
    assert_eq!(summary_of(&["b1", "b1"], &["b1"]), ["b1", "b1"]);
}

#[test]
fn the_next_module_is_the_first_open_and_incomplete_one() {
    let next = |module_slugs: &[&str], completed: &[&str]| {
        let gates = gates(&path(module_slugs), &modules(), &done(completed));
        next_module(&gates).map(str::to_owned)
    };
    assert_eq!(next(&["b1", "b2", "i1"], &["b1"]).unwrap(), "b2");
    assert_eq!(next(&["i1", "b1"], &[]).unwrap(), "b1");
    assert_eq!(next(&["b1", "b2", "i1"], &["b1", "b2", "i1"]), None);
    assert_eq!(next(&[], &[]), None);
}

#[test]
fn a_certificate_signs_the_hash_of_its_claims() {
    let signer = Signer::default();
    let path = path(&["m1", "m2"]);
    let progress = done(&["m1", "m2"]);
    let nanos = now() + TimeDelta::nanoseconds(789);
    let certificate = Certificate::issue(LEARNER, &path, &progress, &signer, nanos).unwrap();
    assert_eq!(certificate.path_slug, "p1");
    assert_eq!(certificate.issued_at, now(), "what the database can keep");
    // From Python: sha256 of "sub=…;path=p1;issued_at=…;modules=m1,m2".
    let expected = "f18d09d8c7eeecbd3467212d7f868e99a1ea20b5603562e514b1cbcb6a84d21e";
    assert_eq!(certificate.verification_hash, expected);
    assert_eq!(*signer.0.lock().unwrap(), [expected]);
    assert_eq!(
        certificate.signed_payload,
        format!("sig:{}", &expected[..8])
    );
}

#[test]
fn a_certificate_requires_every_module() {
    let issue = |path: LearningPath, progress: &[ModuleProgress]| {
        Certificate::issue(LEARNER, &path, progress, &Signer::default(), now())
    };
    for incomplete in [
        vec![progress("m1", 100), progress("m2", 50)],
        vec![progress("m1", 100)],
        vec![],
    ] {
        let refused = issue(path(&["m1", "m2"]), &incomplete).unwrap_err();
        assert!(matches!(
            refused,
            LearningError::CertificateNotEligible { .. }
        ));
        assert_eq!(
            refused.to_string(),
            format!("user {LEARNER} hasn't completed every module in path p1")
        );
    }
    assert!(issue(path(&[]), &[]).is_ok(), "nothing is asked for");
}

#[test]
fn slugs_come_from_the_title_unless_given() {
    let titled = |slug: &str, title: &str| LearningModule {
        title: title.to_owned(),
        ..module(slug, "Beginner")
    };
    for (slug, title, expected) in [
        ("", "Programming Fundamentals", "programming-fundamentals"),
        ("My Slug!", "Ignored", "my-slug"),
    ] {
        assert_eq!(titled(slug, title).validated().unwrap().slug, expected);
    }
    for (slug, title) in [("", "!!!"), (" ", "Title")] {
        let refused = titled(slug, title).validated().unwrap_err();
        assert_eq!(refused.to_string(), "module slug/title must be non-empty");
    }
    let nameless = LearningPath::default().validated().unwrap_err();
    assert_eq!(nameless.to_string(), "path slug/title must be non-empty");
}

#[test]
fn levels_are_checked() {
    let refused = module("m", "Expert").validated().unwrap_err();
    assert_eq!(
        refused.to_string(),
        "level must be one of ('Beginner', 'Intermediate', 'Advanced'), got 'Expert'"
    );
}
