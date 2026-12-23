#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::Utc;
use cyberdyne_domain::quizzes::{
    Answers, DEFAULT_PASSING_SCORE, OptionDraft, QuestionDraft, Quiz, QuizAttempt, QuizDraft,
    QuizError,
};
use uuid::Uuid;

fn question(prompt: &str, options: &[(&str, bool)]) -> QuestionDraft {
    let option = |(text, is_correct): &(&str, bool)| OptionDraft {
        text: (*text).to_owned(),
        is_correct: *is_correct,
    };
    QuestionDraft {
        prompt: prompt.to_owned(),
        explanation: " because ".to_owned(),
        options: options.iter().map(option).collect(),
    }
}

fn quiz(passing_score: i32, questions: Vec<QuestionDraft>) -> Result<Quiz, QuizError> {
    let draft = QuizDraft {
        passing_score,
        questions,
    };
    Quiz::new(Uuid::from_u128(1), draft)
}

fn simple() -> Quiz {
    let questions = vec![
        question("2+2?", &[("3", false), ("4", true), ("5", false)]),
        question("Sky?", &[("Blue", true), ("Green", false)]),
    ];
    quiz(DEFAULT_PASSING_SCORE, questions).unwrap()
}

fn right_answers(quiz: &Quiz) -> Answers {
    let answer = |question: &cyberdyne_domain::quizzes::Question| {
        (question.id, question.correct_option().unwrap().id)
    };
    quiz.questions.iter().map(answer).collect()
}

#[test]
fn quizzes_have_a_bounded_number_of_questions_and_options() {
    let valid = || question("q", &[("a", true), ("b", false)]);
    let long: Vec<_> = (0..7).map(|n| ("o", n == 0)).collect();
    for (score, questions, problem) in [
        (70, vec![], "quiz must have 1-15 questions, got 0"),
        (
            70,
            vec![valid(); 16],
            "quiz must have 1-15 questions, got 16",
        ),
        (0, vec![valid()], "passing_score must be 1-100, got 0"),
        (101, vec![valid()], "passing_score must be 1-100, got 101"),
        (
            70,
            vec![question("q", &long)],
            "must have 2-6 options, got 7",
        ),
        (
            70,
            vec![question("q", &long[..1])],
            "must have 2-6 options, got 1",
        ),
        (
            70,
            vec![question("  ", &[])],
            "question prompt cannot be empty",
        ),
    ] {
        let error = quiz(score, questions).unwrap_err().to_string();
        assert!(error.ends_with(problem), "{error}");
    }
    assert!(quiz(1, vec![valid(); 15]).is_ok());
}

#[test]
fn questions_have_exactly_one_right_option() {
    for (flags, count) in [([false, false], 0), ([true, true], 2)] {
        let question = question("q", &[("a", flags[0]), ("b", flags[1])]);
        let error = quiz(70, vec![question]).unwrap_err().to_string();
        assert!(error.ends_with(&format!(
            "must have exactly one correct option, got {count}"
        )));
    }
}

#[test]
fn text_is_trimmed() {
    let quiz = quiz(70, vec![question(" q ", &[(" a ", true), ("b", false)])]).unwrap();
    let question = &quiz.questions[0];
    let text = (question.prompt.as_str(), question.explanation.as_str());
    assert_eq!(
        (text, question.options[0].text.as_str()),
        (("q", "because"), "a")
    );
}

#[test]
fn right_answers_pass() {
    let quiz = simple();
    let grade = quiz.grade(&right_answers(&quiz)).unwrap();
    assert_eq!((grade.score, grade.passed), (100, true));
    assert!(grade.results.iter().all(|result| result.is_correct));
}

#[test]
fn half_right_fails_and_missing_answers_are_wrong() {
    let quiz = simple();
    let mut answers = right_answers(&quiz);
    answers.pop();
    let grade = quiz.grade(&answers).unwrap();
    assert_eq!((grade.score, grade.passed), (50, false));

    let result = &quiz.grade(&Answers::new()).unwrap().results[0];
    assert_eq!(result.explanation, "because");
    assert_eq!(result.correct_option_id, quiz.questions[0].options[1].id);
    assert_eq!(
        (result.selected_option_id, result.is_correct),
        (None, false)
    );
}

#[test]
fn reaching_the_passing_score_passes() {
    let two = |score| {
        let valid = question("q", &[("a", true), ("b", false)]);
        quiz(score, vec![valid.clone(), valid]).unwrap()
    };
    for (score, passed) in [(50, true), (51, false)] {
        let quiz = two(score);
        let mut answers = right_answers(&quiz);
        answers.pop();
        assert_eq!(quiz.grade(&answers).unwrap().passed, passed);
    }
}

#[test]
fn answers_must_belong_to_the_quiz_to_count() {
    let quiz = simple();
    let (question, stranger) = (quiz.questions[0].id, Uuid::from_u128(9));
    let foreign = Answers::from([(question, stranger), (stranger, stranger)]);
    assert_eq!(
        quiz.check(&foreign).unwrap_err().to_string(),
        format!("option {stranger} does not belong to question {question}")
    );
    let unknown = Answers::from([(stranger, stranger), (question, stranger)]);
    assert_eq!(
        quiz.check(&unknown).unwrap_err().to_string(),
        format!("unknown question {stranger}")
    );
    assert!(quiz.check(&right_answers(&quiz)).is_ok());
    assert_eq!(quiz.grade(&unknown).unwrap().score, 0);
}

#[test]
fn a_stored_question_without_a_right_option_cannot_be_graded() {
    let mut quiz = simple();
    quiz.questions[1].options[0].is_correct = false;
    let error = quiz.grade(&Answers::new()).unwrap_err();
    assert!(matches!(error, QuizError::NoCorrectOption(id) if id == quiz.questions[1].id));
}

#[test]
fn attempts_record_the_grade() {
    let quiz = simple();
    let answers = right_answers(&quiz);
    let grade = quiz.grade(&answers).unwrap();
    let user = Uuid::from_u128(2);
    let attempt = QuizAttempt::new(user, &quiz, &grade, answers.clone(), 3, Utc::now());
    assert_eq!(
        (attempt.attempt_number, attempt.score, attempt.passed),
        (3, 100, true)
    );
    assert_eq!(
        (attempt.quiz_id, attempt.lesson_id),
        (quiz.id, quiz.lesson_id)
    );
    assert_eq!(attempt.answers, answers);
}
