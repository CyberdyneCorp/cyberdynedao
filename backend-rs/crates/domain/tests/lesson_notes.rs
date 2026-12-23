#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::{DateTime, TimeDelta, Utc};
use cyberdyne_domain::lesson_notes::{LessonNote, LessonNoteChanges, LessonNoteDraft};
use uuid::Uuid;

fn now() -> DateTime<Utc> {
    "2026-01-02T03:04:05Z".parse().unwrap()
}

fn draft() -> LessonNoteDraft {
    LessonNoteDraft {
        id: None,
        course_slug: " c ".to_owned(),
        lesson_id: "l1".to_owned(),
        quote: Some(" hi ".to_owned()),
        body: " b ".to_owned(),
    }
}

#[test]
fn text_is_trimmed_and_the_apps_id_kept() {
    let id = Uuid::from_u128(7);
    let synced = LessonNoteDraft {
        id: Some(id),
        ..draft()
    };
    let note = LessonNote::new(Uuid::nil(), synced, now()).unwrap();
    assert_eq!(note.id, id);
    assert_eq!((note.course_slug.as_str(), note.body.as_str()), ("c", "b"));
    assert_eq!(note.quote.as_deref(), Some("hi"));
    let unquoted = LessonNoteDraft {
        quote: Some(String::new()),
        ..draft()
    };
    let note = LessonNote::new(Uuid::nil(), unquoted, now()).unwrap();
    assert_eq!(note.quote, None);
}

#[test]
fn blank_or_long_text_is_refused() {
    let blank_course = LessonNoteDraft {
        course_slug: " ".to_owned(),
        ..draft()
    };
    let long_lesson = LessonNoteDraft {
        lesson_id: "l".repeat(129),
        ..draft()
    };
    let blank_body = LessonNoteDraft {
        body: "   ".to_owned(),
        ..draft()
    };
    let long_quote = LessonNoteDraft {
        quote: Some("q".repeat(4001)),
        ..draft()
    };
    for (bad, message) in [
        (blank_course, "courseSlug must be 1..128 chars"),
        (long_lesson, "lessonId must be 1..128 chars"),
        (blank_body, "body must be 1..10000 chars"),
        (long_quote, "quote must be at most 4000 chars"),
    ] {
        let error = LessonNote::new(Uuid::nil(), bad, now()).unwrap_err();
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn a_quote_is_removed_only_when_asked() {
    let mut note = LessonNote::new(Uuid::nil(), draft(), now()).unwrap();
    let later = now() + TimeDelta::hours(1);
    let body_only = LessonNoteChanges {
        body: Some(" b2 ".to_owned()),
        quote: None,
    };
    note.change(body_only, later).unwrap();
    assert_eq!(
        (note.body.as_str(), note.quote.as_deref()),
        ("b2", Some("hi"))
    );
    assert_eq!((note.created_at, note.updated_at), (now(), Some(later)));
    let quote_only = LessonNoteChanges {
        body: None,
        quote: Some(None),
    };
    note.change(quote_only, later).unwrap();
    assert_eq!((note.body.as_str(), note.quote), ("b2", None));
}
