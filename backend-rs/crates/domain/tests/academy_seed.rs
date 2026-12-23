#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::{DateTime, TimeDelta, Utc};
use cyberdyne_domain::academy_seed::{
    CategoryRule, LessonWrite, ReconciledCourse, SeedCourse, SeedLesson, SeedOption, SeedQuestion,
    SeedQuiz, category_for, reconcile,
};
use cyberdyne_domain::courses::{
    Course, CourseLevel, CourseStatus, Lesson, LessonDraft, LessonType,
};

fn now() -> DateTime<Utc> {
    "2026-05-01T12:00:00Z".parse().unwrap()
}

fn text(title: &str, body: &str) -> SeedLesson {
    SeedLesson {
        title: title.to_owned(),
        lesson_type: LessonType::Text,
        text_body: Some(body.to_owned()),
        content_url: None,
        duration: None,
        quiz: None,
    }
}

fn quiz(title: &str) -> SeedLesson {
    SeedLesson {
        lesson_type: LessonType::Quiz,
        text_body: None,
        quiz: Some(quiz_of(1, &[true, false])),
        ..text(title, "")
    }
}

fn quiz_of(questions: usize, correct: &[bool]) -> SeedQuiz {
    let options = correct.iter().map(|is_correct| SeedOption {
        text: "o".to_owned(),
        is_correct: *is_correct,
    });
    let question = SeedQuestion {
        prompt: "p".to_owned(),
        explanation: String::new(),
        options: options.collect(),
    };
    SeedQuiz {
        passing_score: 70,
        questions: vec![question; questions],
    }
}

fn seed(lessons: Vec<SeedLesson>) -> SeedCourse {
    SeedCourse {
        slug: "c1".to_owned(),
        title: "C1".to_owned(),
        description: "d".to_owned(),
        level: CourseLevel::Beginner,
        lessons,
    }
}

fn apply(existing: Option<Course>, lessons: Vec<SeedLesson>) -> ReconciledCourse {
    reconcile(existing, &seed(lessons), now()).unwrap()
}

fn titles(course: &Course) -> Vec<&str> {
    course.lessons.iter().map(|l| l.title.as_str()).collect()
}

fn authored(course: &Course, title: &str, lesson_type: LessonType) -> Lesson {
    let draft = LessonDraft {
        title: title.to_owned(),
        lesson_type,
        content_url: None,
        text_body: None,
        duration: None,
        sort_order: 99,
    };
    Lesson::new(course.id, draft, now()).unwrap()
}

#[test]
fn a_new_course_is_published_with_its_lessons() {
    let content = seed(vec![text("Intro", "body"), quiz("Quiz: Intro")]);
    let result = reconcile(None, &content, now()).unwrap();
    assert!(result.is_new);
    assert_eq!((result.added, result.matched), (2, 0));
    assert_eq!(result.writes, [LessonWrite::Insert; 2]);
    assert_eq!(result.course.status, CourseStatus::Published);
    assert_eq!(titles(&result.course), ["Intro", "Quiz: Intro"]);
    let quizzes: Vec<_> = result.quizzes(&content).map(|(id, _)| id).collect();
    assert_eq!(quizzes, [result.course.lessons[1].id]);
}

#[test]
fn applying_the_same_content_again_changes_nothing() {
    let lessons = vec![text("Intro", "body"), quiz("Quiz: Intro")];
    let first = apply(None, lessons.clone()).course;
    let second = apply(Some(first.clone()), lessons);
    assert!(!second.is_new);
    assert_eq!((second.added, second.matched), (0, 2));
    assert_eq!(second.writes, [LessonWrite::Touch, LessonWrite::Nothing]);
    assert_eq!(second.course, first);
}

#[test]
fn lessons_are_updated_in_place_and_unmentioned_ones_kept() {
    let mut course = apply(None, vec![text("Intro", "old"), text("Next", "b")]).course;
    let by_hand = authored(&course, "By hand", LessonType::Quiz);
    course.lessons.insert(0, by_hand.clone());
    let intro = course.lessons[1].id;

    let result = apply(
        Some(course),
        vec![text("First", "a"), text("INTRO", "new"), text("Next", "b")],
    );
    assert_eq!(
        titles(&result.course),
        ["First", "Intro", "Next", "By hand"],
        "a matched lesson keeps the title it has"
    );
    let updated = &result.course.lessons[1];
    assert_eq!(
        (updated.id, updated.text_body.as_deref()),
        (intro, Some("new"))
    );
    assert_eq!(result.course.lessons[3].id, by_hand.id);
    let positions: Vec<_> = result.course.lessons.iter().map(|l| l.sort_order).collect();
    assert_eq!(positions, [0, 1, 2, 3]);
    assert_eq!(result.writes[0], LessonWrite::Insert);
    assert_eq!(result.writes[1..], [LessonWrite::Update; 3]);
}

#[test]
fn a_lesson_of_another_type_keeps_its_content() {
    let mut course = apply(None, vec![]).course;
    let clash = authored(&course, "Intro", LessonType::Quiz);
    course.lessons.push(clash.clone());
    let result = apply(Some(course), vec![text("Intro", "new")]);
    assert_eq!((result.added, result.matched), (0, 0));
    let kept = &result.course.lessons[0];
    assert_eq!(kept.id, clash.id);
    assert_eq!(
        (kept.lesson_type, &kept.text_body),
        (LessonType::Quiz, &None)
    );
}

#[test]
fn videos_refresh_their_address_and_companion_text() {
    let video = |url: &str, body: Option<&str>| SeedLesson {
        lesson_type: LessonType::Video,
        content_url: Some(url.to_owned()),
        text_body: body.map(str::to_owned),
        ..text("Watch", "")
    };
    let first = apply(None, vec![video("https://x.test/old", None)]).course;
    let id = first.lessons[0].id;
    let second = apply(
        Some(first),
        vec![video("https://x.test/new", Some("## Summary"))],
    );
    let watch = &second.course.lessons[0];
    assert_eq!(watch.id, id);
    assert_eq!(watch.content_url.as_deref(), Some("https://x.test/new"));
    assert_eq!(watch.text_body.as_deref(), Some("## Summary"));
}

#[test]
fn a_course_unpublished_by_hand_is_published_again_with_its_first_date() {
    let mut course = apply(None, vec![]).course;
    course.unpublish(now());
    let later = now() + TimeDelta::days(1);
    let again = reconcile(Some(course), &seed(vec![]), later)
        .unwrap()
        .course;
    assert_eq!(again.status, CourseStatus::Published);
    assert_eq!(again.published_at, Some(now()));
}

#[test]
fn quizzes_have_one_right_answer_per_question() {
    let problem = |quiz: SeedQuiz| quiz.validate().unwrap_err();
    assert_eq!(quiz_of(15, &[false, true]).validate(), Ok(()));
    assert_eq!(
        problem(quiz_of(0, &[true, false])),
        "quiz must have 1-15 questions, got 0"
    );
    assert!(problem(quiz_of(16, &[true, false])).contains("got 16"));
    for options in [&[false, false][..], &[true, true]] {
        assert!(problem(quiz_of(1, options)).contains("exactly one correct option"));
    }
    for options in [
        &[true][..],
        &[true, false, false, false, false, false, false],
    ] {
        assert!(problem(quiz_of(1, options)).contains("must have 2-6 options"));
    }
    let score = SeedQuiz {
        passing_score: 101,
        ..quiz_of(1, &[true, false])
    };
    assert_eq!(problem(score), "passing_score must be 1-100, got 101");
}

#[test]
fn the_first_category_rule_that_matches_wins() {
    let rule = |category: &str, slugs: &[&str], prefixes: &[&str]| CategoryRule {
        category: category.to_owned(),
        slugs: slugs.iter().map(|s| (*s).to_owned()).collect(),
        prefixes: prefixes.iter().map(|s| (*s).to_owned()).collect(),
    };
    let rules = [
        rule("foundations", &["algorithms-logic"], &["python-"]),
        rule("algorithms", &[], &["algorithms-"]),
    ];
    assert_eq!(
        category_for(&rules, "algorithms-logic"),
        Some("foundations")
    );
    assert_eq!(
        category_for(&rules, "algorithms-basics"),
        Some("algorithms")
    );
    assert_eq!(category_for(&rules, "python-course"), Some("foundations"));
    assert_eq!(category_for(&rules, "linux-basics"), None);
}
