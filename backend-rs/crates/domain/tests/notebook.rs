#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::{DateTime, TimeDelta, Utc};
use cyberdyne_domain::notebook::{
    Flashcard, Note, NoteContent, NoteKind, Recall, next_interval_days,
};
use uuid::Uuid;

fn now() -> DateTime<Utc> {
    "2026-01-02T03:04:05Z".parse().unwrap()
}

fn content(title: &str) -> NoteContent {
    NoteContent {
        title: title.to_owned(),
        kind: NoteKind::Code,
        body: "b".to_owned(),
        course_slug: None,
        lesson_id: None,
        code: None,
        language: None,
        run_result: None,
        plot_refs: Vec::new(),
        tags: Vec::new(),
    }
}

fn note() -> Note {
    Note::new(Uuid::from_u128(1), content("  Trig  "), now()).unwrap()
}

#[test]
fn titles_are_trimmed_and_never_blank_or_too_long() {
    let trimmed = note();
    assert_eq!(trimmed.content.title, "Trig");
    assert_eq!(trimmed.updated_at, Some(now()));
    assert!(Note::new(Uuid::nil(), content(&"é".repeat(200)), now()).is_ok());
    for bad in ["   ".to_owned(), "é".repeat(201)] {
        let error = Note::new(Uuid::nil(), content(&bad), now()).unwrap_err();
        assert_eq!(error.to_string(), "title must be 1..200 chars");
    }
}

#[test]
fn rewriting_keeps_identity() {
    let mut rewritten = note();
    let later = now() + TimeDelta::hours(1);
    rewritten.rewrite(content("Renamed"), later).unwrap();
    let expected = Note {
        content: content("Renamed"),
        updated_at: Some(later),
        id: rewritten.id,
        ..note()
    };
    assert_eq!(rewritten, expected);
}

#[test]
fn flashcards_need_a_question_and_an_answer() {
    let card = Flashcard::new(Uuid::nil(), " Q? ", " A ", now()).unwrap();
    assert_eq!((card.question.as_str(), card.answer.as_str()), ("Q?", "A"));
    let long = "x".repeat(2001);
    for (question, answer, message) in [
        ("  ", "A", "question must be 1..2000 chars"),
        ("Q", " ", "answer must be 1..2000 chars"),
        ("Q", long.as_str(), "answer must be 1..2000 chars"),
    ] {
        let error = Flashcard::new(Uuid::nil(), question, answer, now()).unwrap_err();
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn intervals_grow_with_recall() {
    for (previous, [again, hard, good, easy]) in [
        (0, [1, 1, 2, 4]),
        (1, [1, 2, 2, 2]),
        // 12.5 rounds to the even neighbour.
        (5, [1, 6, 10, 12]),
        (10, [1, 12, 20, 25]),
        (300, [1, 360, 365, 365]),
        (365, [1, 365, 365, 365]),
    ] {
        let next = |recall| next_interval_days(previous, recall);
        assert_eq!(next(Recall::Again), again, "{previous}");
        assert_eq!(next(Recall::Hard), hard, "{previous}");
        assert_eq!(next(Recall::Good), good, "{previous}");
        assert_eq!(next(Recall::Easy), easy, "{previous}");
    }
}

#[test]
fn a_review_schedules_the_next_one() {
    let mut reviewed = note();
    let later = now() + TimeDelta::hours(1);
    reviewed.record_review(Recall::Good, later);
    assert_eq!(reviewed.review.interval_days, 2);
    assert_eq!(reviewed.review.reviewed_at, Some(later));
    let due = later + TimeDelta::days(2);
    assert_eq!(reviewed.review.next_review_at, Some(due));
    assert_eq!(reviewed.updated_at, Some(later));
}
