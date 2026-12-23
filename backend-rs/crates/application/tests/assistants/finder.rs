use std::sync::Arc;

use cyberdyne_application::course_finder::{CatalogIndex, read_question, scan};
use cyberdyne_domain::course_finder::{CatalogEntry, ScanQuery};

use crate::world::*;

fn catalog(sight: &'static str) -> Arc<World> {
    let entry = |slug: &str, text: &str| CatalogEntry {
        course_slug: slug.to_owned(),
        lesson_id: None,
        text: text.to_owned(),
    };
    Arc::new(World {
        sight,
        texts: vec![
            entry("cooking", "bread and butter pudding"),
            entry("calculus", "derivative and integral calculus"),
        ],
        ..World::default()
    })
}

fn index(world: &Arc<World>) -> CatalogIndex {
    CatalogIndex::new(world.clone(), world.clone())
}

#[tokio::test]
async fn the_best_course_comes_first() {
    let world = catalog("");
    let found = index(&world)
        .search("derivative calculus and")
        .await
        .unwrap();
    let slugs: Vec<_> = found
        .iter()
        .map(|found| found.course_slug.as_str())
        .collect();
    assert_eq!(slugs, ["calculus", "cooking"]);
}

#[tokio::test]
async fn unrelated_and_blank_queries_match_nothing() {
    let world = catalog("");
    let index = index(&world);
    assert!(index.search("zzz qqq").await.unwrap().is_empty());
    assert!(index.search("  ").await.unwrap().is_empty());
    let empty: Arc<World> = Arc::default();
    let nothing = CatalogIndex::new(empty.clone(), empty);
    assert!(nothing.search("calculus").await.unwrap().is_empty());
}

#[tokio::test]
async fn the_catalog_is_embedded_once() {
    let world = catalog("");
    let index = index(&world);
    for _ in 0..3 {
        index.search("calculus").await.unwrap();
    }
    let asked = world.asked();
    assert_eq!(
        asked
            .iter()
            .filter(|entry| *entry == "catalog texts")
            .count(),
        1
    );
    assert_eq!(asked.len(), 5);
}

#[tokio::test]
async fn a_photo_leads_to_courses_or_is_returned_as_read() {
    let sight = r#"{"question": "What is a derivative", "subject": "calculus", "keywords": []}"#;
    let world = catalog(sight);
    let found = scan(world.as_ref(), &index(&world), b"png", "image/png")
        .await
        .unwrap();
    assert_eq!(found.matches[0].course_slug, "calculus");

    let world = catalog(r#"{"question": "Who won", "subject": "sport", "keywords": ["cup"]}"#);
    let found = scan(world.as_ref(), &index(&world), b"png", "image/png")
        .await
        .unwrap();
    assert!(found.matches.is_empty());
    assert_eq!(found.query.keywords, ["cup"]);
    assert_eq!(world.asked()[3], "embed Who won sport cup");
}

async fn read(answer: &'static str) -> ScanQuery {
    let world = World {
        sight: answer,
        ..World::default()
    };
    read_question(&world, b"png", "image/png").await.unwrap()
}

#[tokio::test]
async fn questions_are_read_however_the_model_wraps_them() {
    let expected = ScanQuery {
        question: "Q".to_owned(),
        subject: Some("S".to_owned()),
        keywords: vec!["a".to_owned(), "b".to_owned()],
    };
    for answer in [
        r#"{"question": "Q", "subject": "S", "keywords": ["a", "b"]}"#,
        "```json\n{\"question\": \"Q\", \"subject\": \"S\", \"keywords\": [\"a\", \"b\"]}\n```",
        r#"Sure! {"question": "Q", "subject": "S", "keywords": ["a", "b"]} Good luck."#,
        r#"{"question": "Q", "subject": "S", "keywords": ["a", 3, null, " ", "b"]}"#,
    ] {
        assert_eq!(read(answer).await, expected, "{answer}");
    }
    assert_eq!(
        read(r#"{"question": "Q", "subject": " "}"#).await.subject,
        None
    );
}

#[tokio::test]
async fn an_answer_without_json_is_the_question() {
    let found = read(" What is 2 + 2? ").await;
    assert_eq!(
        (found.question.as_str(), found.subject),
        ("What is 2 + 2?", None)
    );
}
