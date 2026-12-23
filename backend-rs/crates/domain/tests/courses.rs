#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::{DateTime, TimeDelta, Utc};
use cyberdyne_domain::certificates::{CertificateSigner, SignerUnavailable, VerificationKey};
use cyberdyne_domain::courses::{
    Completion, Course, CourseCertificate, CourseChanges, CourseDraft, CourseError, CourseLevel,
    CourseOutline, CourseProgress, CourseStatus, Lesson, LessonChanges, LessonDraft, LessonName,
    LessonProgress, LessonType, parse_level,
};
use uuid::Uuid;

fn now() -> DateTime<Utc> {
    "2026-05-01T12:00:00.123456789Z".parse().unwrap()
}

fn draft(title: &str) -> CourseDraft {
    CourseDraft {
        title: title.to_owned(),
        description: " d ".to_owned(),
        level: CourseLevel::Beginner,
        slug: None,
        mandatory: false,
        sort_order: 0,
    }
}

fn course(title: &str) -> Course {
    Course::new(draft(title), now()).unwrap()
}

fn lesson_draft(lesson_type: LessonType) -> LessonDraft {
    LessonDraft {
        title: " Intro ".to_owned(),
        lesson_type,
        content_url: None,
        text_body: None,
        duration: None,
        sort_order: 0,
    }
}

fn lesson(draft: LessonDraft) -> Result<Lesson, String> {
    Lesson::new(Uuid::new_v4(), draft, now()).map_err(|error| error.to_string())
}

#[test]
fn courses_start_as_drafts_named_after_their_title() {
    let course = course("  Intro to Rust! ");
    assert_eq!(course.title, "Intro to Rust!");
    assert_eq!(course.slug, "intro-to-rust");
    assert_eq!(course.description, "d");
    assert_eq!(course.status, CourseStatus::Draft);
    assert_eq!((course.published_at, course.due_at), (None, None));
    assert!(course.lessons.is_empty());
}

#[test]
fn slugs_are_normalised_and_never_empty() {
    let with_slug = |title: &str, slug: &str| {
        let slug = Some(slug.to_owned());
        let course = Course::new(
            CourseDraft {
                slug,
                ..draft(title)
            },
            now(),
        );
        course.map(|c| c.slug).map_err(|error| error.to_string())
    };
    assert_eq!(with_slug("X", "My Course_1").unwrap(), "my-course-1");
    assert_eq!(with_slug("From Title", "").unwrap(), "from-title");
    assert_eq!(
        with_slug("X", "!!!").unwrap_err(),
        "slug normalises to empty"
    );
    assert_eq!(with_slug("  ", "x").unwrap_err(), "title cannot be empty");
}

#[test]
fn levels_are_read_by_name() {
    for level in [
        CourseLevel::Beginner,
        CourseLevel::Intermediate,
        CourseLevel::Advanced,
    ] {
        assert_eq!(parse_level(level.as_str()).unwrap(), level);
    }
    assert_eq!(
        parse_level("Expert").unwrap_err().to_string(),
        "level must be one of ['Beginner', 'Intermediate', 'Advanced'], got 'Expert'"
    );
}

#[test]
fn publishing_again_keeps_the_first_date() {
    let mut course = course("X");
    let later = now() + TimeDelta::days(1);
    course.publish(now());
    assert_eq!(course.status, CourseStatus::Published);
    course.unpublish(later);
    assert_eq!(course.status, CourseStatus::Draft);
    course.publish(later);
    assert_eq!(course.published_at, Some(now()));
    assert_eq!(course.updated_at, Some(later));
}

#[test]
fn deadlines_are_set_and_cleared() {
    let mut course = course("X");
    course.set_deadline(Some(now()), now());
    assert_eq!(course.due_at, Some(now()));
    course.set_deadline(None, now());
    assert_eq!(course.due_at, None);
}

#[test]
fn only_the_fields_given_change() {
    let mut course = course("X");
    let changes = CourseChanges {
        title: Some(" Y ".to_owned()),
        mandatory: Some(true),
        ..CourseChanges::default()
    };
    course.change(changes).unwrap();
    assert_eq!((course.title.as_str(), course.mandatory), ("Y", true));
    assert_eq!(
        (course.slug.as_str(), course.description.as_str()),
        ("x", "d")
    );
    let blank = CourseChanges {
        title: Some(" ".to_owned()),
        ..CourseChanges::default()
    };
    assert!(course.change(blank).is_err());
}

#[test]
fn lessons_need_the_content_their_type_shows() {
    let cases = [
        (LessonType::Text, Err("text lesson requires a text_body")),
        (
            LessonType::Video,
            Err("video lesson requires a content_url"),
        ),
        (LessonType::Pdf, Err("pdf lesson requires a content_url")),
        (
            LessonType::Presentation,
            Err("presentation lesson requires a content_url"),
        ),
        (LessonType::Quiz, Ok(())),
        (LessonType::Code, Ok(())),
    ];
    for (lesson_type, expected) in cases {
        let bare = lesson(lesson_draft(lesson_type)).map(|_| ());
        assert_eq!(bare, expected.map_err(str::to_owned), "{lesson_type:?}");
        let complete = LessonDraft {
            content_url: Some("https://x.test/v".to_owned()),
            text_body: Some("body".to_owned()),
            ..lesson_draft(lesson_type)
        };
        let complete = lesson(complete).unwrap();
        assert_eq!(complete.title, "Intro");
        assert_eq!(complete.text_body.as_deref(), Some("body"));
    }
    let blank = LessonDraft {
        text_body: Some("  ".to_owned()),
        ..lesson_draft(LessonType::Text)
    };
    assert!(lesson(blank).is_err());
    let untitled = LessonDraft {
        title: " ".to_owned(),
        ..lesson_draft(LessonType::Quiz)
    };
    assert_eq!(lesson(untitled).unwrap_err(), "title cannot be empty");
}

#[test]
fn changed_lessons_still_need_their_content() {
    let video = LessonDraft {
        content_url: Some("https://x.test/old".to_owned()),
        ..lesson_draft(LessonType::Video)
    };
    let mut video = lesson(video).unwrap();
    let changes = LessonChanges {
        content_url: Some("https://x.test/new".to_owned()),
        duration: Some("5 min".to_owned()),
        ..LessonChanges::default()
    };
    video.change(changes, now()).unwrap();
    assert_eq!(video.content_url.as_deref(), Some("https://x.test/new"));
    assert_eq!(video.duration.as_deref(), Some("5 min"));
    let cleared = LessonChanges {
        content_url: Some(String::new()),
        ..LessonChanges::default()
    };
    assert!(matches!(
        video.change(cleared, now()),
        Err(CourseError::InvalidLessonContent(_))
    ));
}

fn progress(percent: i32) -> Result<LessonProgress, CourseError> {
    let id = Uuid::new_v4();
    LessonProgress::new(id, id, id, percent, now())
}

#[test]
fn a_lesson_is_completed_exactly_at_100_percent() {
    let mut row = progress(0).unwrap();
    assert!(!row.is_completed());
    row.update(100, now()).unwrap();
    assert!(row.is_completed());
    row.update(100, now() + TimeDelta::days(1)).unwrap();
    assert_eq!(row.completed_at, Some(now()));
    row.update(40, now()).unwrap();
    assert_eq!((row.is_completed(), row.completed_at), (false, None));
    assert!(progress(100).unwrap().is_completed());
}

#[test]
fn percentages_stay_in_range() {
    for percent in [-1, 101] {
        assert_eq!(
            progress(percent).unwrap_err().to_string(),
            format!("percent must be 0..100, got {percent}")
        );
        assert!(progress(0).unwrap().update(percent, now()).is_err());
    }
}

/// A course of `total` lessons of which the learner completed the first `completed`.
fn standing(total: usize, completed: usize) -> CourseProgress {
    let name = |n: usize| LessonName {
        id: Uuid::from_u128(n as u128),
        title: format!("L{n}"),
    };
    let course = CourseOutline {
        id: Uuid::from_u128(999),
        slug: "c1".to_owned(),
        // Out of id order, which must not matter to a certificate.
        lessons: (0..total).rev().map(name).collect(),
    };
    let rows: Vec<_> = (0..completed)
        .map(|n| LessonProgress {
            lesson_id: Uuid::from_u128(n as u128),
            ..progress(100).unwrap()
        })
        .collect();
    CourseProgress::new(course, &rows)
}

#[test]
fn completion_counts_finished_lessons() {
    for (total, completed, percent, complete) in [
        (0, 0, 0, false),
        (3, 1, 33, false),
        (8, 1, 12, false),
        (2, 2, 100, true),
    ] {
        let completion = standing(total, completed).completion;
        assert_eq!(completion.percent(), percent, "{completed} of {total}");
        assert_eq!(completion.is_complete(), complete);
    }
    let half = Completion {
        total: 200,
        completed: 1,
    };
    assert_eq!(half.percent(), 0);
}

struct Echo;

impl CertificateSigner for Echo {
    fn sign(&self, message: &str) -> Result<String, SignerUnavailable> {
        Ok(format!("signed {message}"))
    }

    fn verify(&self, message: &str, signature: &str) -> Result<bool, SignerUnavailable> {
        Ok(self.sign(message)? == signature)
    }

    fn verification_key(&self) -> Result<VerificationKey, SignerUnavailable> {
        Err(SignerUnavailable("none".to_owned()))
    }
}

/// The hash was computed with the Python service, whose certificates must stay verifiable.
#[test]
fn certificates_sign_who_completed_what_and_when() {
    let user = Uuid::from_u128(7);
    let issued = CourseCertificate::issue(user, &standing(2, 2), &Echo, now()).unwrap();
    assert_eq!(issued.course_slug, "c1");
    assert_eq!(issued.issued_at.timestamp_subsec_nanos(), 123_456_000);
    assert_eq!(
        issued.verification_hash,
        "ebefd5ca46ff7a2e9a84404d86fd5e5496f32e92720894ac27e2ed86b249221a"
    );
    let signature = format!("signed {}", issued.verification_hash);
    assert_eq!(issued.signed_payload, signature);
}

#[test]
fn certificates_need_every_lesson() {
    for (total, completed) in [(2, 1), (0, 0)] {
        let refused = CourseCertificate::issue(
            Uuid::from_u128(7),
            &standing(total, completed),
            &Echo,
            now(),
        );
        assert_eq!(
            refused.unwrap_err().to_string(),
            "user 00000000-0000-0000-0000-000000000007 hasn't completed every lesson in course c1"
        );
    }
}
