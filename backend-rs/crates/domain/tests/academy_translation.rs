#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use cyberdyne_domain::academy_translation::markdown::{Masked, segments};
use cyberdyne_domain::academy_translation::{Failure, Passage, PassageKind, Report};
use uuid::Uuid;

fn passage(kind: PassageKind, title: &str, body: Option<&str>) -> Passage {
    Passage {
        kind,
        id: Uuid::nil(),
        title: title.to_owned(),
        body: body.map(str::to_owned),
        translated_from: None,
    }
}

fn failure() -> Failure {
    Failure {
        kind: PassageKind::Lesson,
        id: Uuid::nil(),
        label: "Machine learning on omics".to_owned(),
        error: "translation dropped 1 protected span(s) for pt-BR".to_owned(),
    }
}

#[test]
fn code_mathematics_and_marked_text_are_masked_and_restored() {
    let markdown = "Say [[keep]]the `pipeline`\nnow[[/keep]], $A = 1$ or `A | B`.\n\n\
                    ```python\nx = \"$1$\"\n```\n\n$$y =\nx$$ and $5";
    let masked = Masked::new(markdown);
    assert_eq!(
        masked.text,
        "Say [[KEEP0]], [[KEEP4]] or [[KEEP3]].\n\n[[KEEP1]]\n\n[[KEEP2]] and $5"
    );
    assert_eq!(masked.placeholders().len(), 5);
    assert_eq!(masked.restore(&masked.text), markdown);
}

#[test]
fn text_hidden_inside_hidden_text_is_restored_too() {
    let markdown = "from $5 with `code` to $6";
    let masked = Masked::new(markdown);
    assert_eq!(masked.text, "from [[KEEP1]]6");
    assert_eq!(masked.restore(&masked.text), markdown);
}

#[test]
fn segments_end_between_paragraphs() {
    assert_eq!(segments("aa\n\nbb\n\ncc", 6), ["aa\n\nbb", "cc"]);
    assert_eq!(
        segments("éé\n\néé", 6),
        ["éé\n\néé"],
        "characters, not bytes"
    );
    assert_eq!(segments("a\n\nlong one\n\nb", 3), ["a", "long one", "b"]);
    assert_eq!(segments("", 3), [""; 0]);
}

#[test]
fn the_source_covers_both_texts() {
    use PassageKind::{Lesson, Option, Question};
    assert_eq!(passage(Question, "Q", Some("E")).source(), "Q\0E");
    assert_eq!(passage(Lesson, "L", None).source(), "L\0");
    assert_eq!(passage(Option, "O", None).source(), "O");
}

#[test]
fn labels_are_short_and_on_one_line() {
    let label = |title: &str| passage(PassageKind::Lesson, title, None).label();
    assert_eq!(label("  a \n b\t"), "a b");
    assert_eq!(label(&"é".repeat(80)), "é".repeat(80));
    assert_eq!(label(&"é".repeat(81)), format!("{}…", "é".repeat(80)));
}

#[test]
fn a_problem_names_the_first_failures_and_counts_the_rest() {
    let mut report = Report::default();
    assert_eq!(report.problem(), None);
    report.failures = vec![failure()];
    assert_eq!(
        report.problem().unwrap(),
        "1 field(s) failed to translate: lesson \"Machine learning on omics\" \
         (00000000-0000-0000-0000-000000000000): \
         translation dropped 1 protected span(s) for pt-BR"
    );
    report.failures = vec![failure(); 8];
    let problem = report.problem().unwrap();
    assert!(problem.starts_with("8 field(s) failed to translate: "));
    assert_eq!(problem.matches("omics").count(), 5);
    assert!(problem.ends_with("; … and 3 more"));
}
