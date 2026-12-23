use cyberdyne_application::academy_translation::{
    Style, TextError, digest, select_courses, translate_course, translate_text,
};
use cyberdyne_domain::academy_translation::PassageKind::{Course, Lesson, Option, Question};
use cyberdyne_domain::academy_translation::markdown::MAX_SEGMENT_CHARS;
use cyberdyne_domain::academy_translation::{CourseRef, Report};
use uuid::Uuid;

use crate::fakes::{Academy, Behaviour, Model, passage};

const LESSON: &str = "# Sets and functions

A **set** is a collection: $A = \\{1, 2, 3\\}$. The union is `A | B`.

```python
result = union(a, b)
```

```plot
{\"expr\": \"x^2\", \"label\": \"f(x)\"}
```

$$y = A\\sin(\\omega x) + c$$
";

async fn markdown(model: &Model, text: &str) -> Result<String, TextError> {
    translate_text(model, text, "pt-BR", Style::Markdown).await
}

async fn run(academy: &Academy, model: &Model, languages: &[&str]) -> Report {
    translate_course(academy, model, Uuid::nil(), languages)
        .await
        .unwrap()
}

fn algebra() -> Academy {
    Academy::new(vec![
        passage(Course, "Algebra", Some("Learn algebra")),
        passage(Lesson, "Intro", Some("Some prose.")),
        passage(Lesson, "Check", None),
        passage(Question, "Q?", Some("because")),
        passage(Option, "a", None),
        passage(Option, "b", None),
    ])
}

#[tokio::test]
async fn only_prose_reaches_the_model() {
    let model = Model::new(Behaviour::Echo);
    let translated = markdown(&model, LESSON).await.unwrap();
    assert_eq!(translated, format!("[T] {LESSON}"));
    let asked = model.asked();
    assert_eq!(asked.len(), 1, "a short text is one request");
    for hidden in ["union(a, b)", "x^2", "omega", "A | B", "{1, 2"] {
        assert!(!asked[0].1.contains(hidden), "{hidden}");
    }

    let marked = "Se dice [[keep]]the deployment pipeline[[/keep]] aquí.";
    let translated = markdown(&model, marked).await.unwrap();
    assert_eq!(translated, format!("[T] {marked}"));
}

#[tokio::test]
async fn blank_text_is_not_sent() {
    let model = Model::new(Behaviour::Echo);
    for blank in ["", " \n\u{1f}"] {
        assert_eq!(markdown(&model, blank).await.unwrap(), blank);
    }
    assert!(model.asked().is_empty());
}

#[tokio::test]
async fn short_fields_are_not_asked_to_keep_a_structure() {
    let model = Model::new(Behaviour::Echo);
    translate_text(&model, "DAC", "fr", Style::Plain)
        .await
        .unwrap();
    translate_text(&model, "# Body", "fr", Style::Markdown)
        .await
        .unwrap();
    let asked = model.asked();
    let (plain, rich) = (&asked[0].0, &asked[1].0);
    assert!(plain.contains("into French.\nRules:\n- Return ONLY"));
    assert!(plain.contains("do NOT add headings"));
    assert!(!plain.contains("Keep all Markdown structure"));
    assert!(rich.contains("Academy into French. Translate ONLY"));
    assert!(rich.contains("- Keep all Markdown structure"));
}

#[tokio::test]
async fn lost_code_is_an_error() {
    let model = Model::new(Behaviour::DropAbove(0));
    let lost = markdown(&model, LESSON).await;
    assert_eq!(lost, Err(TextError::Dropped { placeholders: 5 }));
}

#[tokio::test]
async fn long_lessons_are_translated_in_pieces() {
    let section =
        |i| format!("## Section {i}\n\nThis paragraph {i} explains a concept with `v_{i}` inline.");
    let body: Vec<_> = (0..200).map(section).collect();
    let body = body.join("\n\n");
    let model = Model::new(Behaviour::DropAbove(MAX_SEGMENT_CHARS));
    let translated = markdown(&model, &body).await.unwrap();
    assert_eq!(model.asked().len(), 3);
    assert_eq!(translated.replace("[T] ", ""), body);
}

#[tokio::test]
async fn every_text_is_translated_and_stored_once() {
    let academy = algebra();
    let model = Model::new(Behaviour::Echo);
    let report = run(&academy, &model, &["pt-BR", "es"]).await;
    assert_eq!((report.translated, report.skipped), (12, 0));
    let saved = academy.saved();
    let texts = |row: usize| (saved[row].title.as_str(), saved[row].body.as_deref());
    assert_eq!(texts(1), ("[T] Intro", Some("[T] Some prose.")));
    assert_eq!(texts(2), ("[T] Check", None));
    assert_eq!(saved[0].source_hash, digest("Algebra\0Learn algebra"));

    let asked = model.asked().len();
    let again = run(&academy, &model, &["pt-BR", "es"]).await;
    assert_eq!((again.translated, again.skipped), (0, 12));
    assert_eq!(model.asked().len(), asked);
}

#[tokio::test]
async fn only_what_changed_is_translated_again() {
    let mut academy = algebra();
    let model = Model::new(Behaviour::Echo);
    run(&academy, &model, &["fr"]).await;
    academy.passages[1].body = Some("Other prose.".to_owned());
    academy.passages[4].title = "c".to_owned();
    let report = run(&academy, &model, &["fr"]).await;
    assert_eq!((report.translated, report.skipped), (2, 4));
    assert_eq!(academy.saved()[6].id, academy.passages[1].id);
}

#[tokio::test]
async fn english_is_never_a_target() {
    let academy = algebra();
    let report = run(&academy, &Model::new(Behaviour::Echo), &["en"]).await;
    assert_eq!(report, Report::default());
    assert!(academy.saved().is_empty());
}

#[tokio::test]
async fn a_garbled_text_is_reported_and_left_out() {
    let lesson = passage(Lesson, "Omics", Some("prose `code` and $x$ more"));
    let id = lesson.id;
    let academy = Academy::new(vec![passage(Course, "T", Some("d")), lesson]);
    let report = run(&academy, &Model::new(Behaviour::DropAbove(0)), &["pt-BR"]).await;
    assert_eq!(report.translated, 1, "the course has nothing to lose");
    assert_eq!(academy.saved().len(), 1);
    let [failure] = &report.failures[..] else {
        panic!("one failure")
    };
    assert_eq!(
        failure.to_string(),
        format!("lesson \"Omics\" ({id}): translation dropped 2 protected span(s) for pt-BR")
    );
}

#[tokio::test]
async fn nothing_is_stored_when_the_model_fails() {
    let academy = algebra();
    let model = Model::new(Behaviour::FailOn("because"));
    let failed = translate_course(&academy, &model, Uuid::nil(), &["es"]).await;
    assert_eq!(failed.unwrap_err().to_string(), "boom");
    assert!(academy.saved().is_empty());
}

#[test]
fn courses_are_chosen_by_slug_or_limit() {
    let picked = |slug, limit| -> String {
        let course = |slug: &str| CourseRef {
            id: Uuid::nil(),
            slug: slug.to_owned(),
        };
        let courses = ["a", "b", "c"].map(course).to_vec();
        let picked = select_courses(courses, slug, limit);
        picked.into_iter().map(|course| course.slug).collect()
    };
    assert_eq!(picked(None, None), "abc");
    assert_eq!(picked(Some("b"), None), "b");
    assert_eq!(picked(Some("zzz"), None), "");
    assert_eq!(picked(None, Some(2)), "ab");
    assert_eq!(picked(None, Some(-1)), "");
    assert_eq!(picked(Some("c"), Some(1)), "c");
}
