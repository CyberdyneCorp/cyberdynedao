#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use cyberdyne_application::notebook::ai::{MAX_GENERATED_FLASHCARDS, draft_flashcards, summarize};
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, LlmResponse, ProviderError};
use cyberdyne_domain::notebook::{Note, NoteContent, NoteKind};
use futures_core::stream::BoxStream;
use serde_json::{Value, json};
use uuid::Uuid;

/// Answers with a fixed reply and remembers what it was asked.
struct Scripted {
    reply: Result<String, ProviderError>,
    asked: Mutex<Vec<(String, String)>>,
}

impl Scripted {
    fn new(reply: impl Into<String>) -> Self {
        Self {
            reply: Ok(reply.into()),
            asked: Mutex::default(),
        }
    }

    fn asked(self) -> (String, String) {
        let mut asked = self.asked.into_inner().unwrap();
        assert_eq!(asked.len(), 1);
        asked.remove(0)
    }
}

#[async_trait]
impl ChatModel for Scripted {
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        let [message] = request.messages else {
            panic!("one message")
        };
        let asked = (request.system_prompt.to_owned(), message.content.clone());
        self.asked.lock().unwrap().push(asked);
        Ok(LlmResponse {
            content: self.reply.clone()?,
            ..LlmResponse::default()
        })
    }

    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        unimplemented!("not used")
    }
}

fn note() -> Note {
    let content = NoteContent {
        title: "Ohm's Law".to_owned(),
        kind: NoteKind::Theory,
        body: "V = I * R".to_owned(),
        course_slug: None,
        lesson_id: None,
        code: None,
        language: None,
        run_result: None,
        plot_refs: Vec::new(),
        tags: Vec::new(),
    };
    Note::new(Uuid::from_u128(1), content, Utc::now()).unwrap()
}

async fn drafted(reply: &str) -> Vec<(String, String)> {
    let cards = draft_flashcards(&Scripted::new(reply), &note()).await;
    let pair = |card: cyberdyne_domain::notebook::Flashcard| (card.question, card.answer);
    cards.unwrap().into_iter().map(pair).collect()
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(q, a): &(&str, &str)| ((*q).to_owned(), (*a).to_owned());
    expected.iter().map(owned).collect()
}

#[tokio::test]
async fn cards_are_read_from_a_json_array() {
    let two = r#"[{"question": "Q1?", "answer": "A1"}, {"question": "Q2?", "answer": " A2 "}]"#;
    assert_eq!(drafted(two).await, pairs(&[("Q1?", "A1"), ("Q2?", "A2")]));
    let one = r#"[{"question": "Q", "answer": "A"}]"#;
    for fenced in [
        format!("```json\n{one}\n```"),
        format!(" ```\n{one}\n``` \n"),
        format!("```{one}```"),
        format!("```json\n{one}"),
    ] {
        assert_eq!(drafted(&fenced).await, pairs(&[("Q", "A")]), "{fenced}");
    }
}

#[tokio::test]
async fn anything_else_makes_no_cards() {
    for reply in [
        "I'm running in offline mode — set OPENAI_API_KEY.",
        "",
        "```",
        r#"{"question": "Q", "answer": "A"}"#,
        "[",
    ] {
        assert_eq!(drafted(reply).await, [], "{reply}");
    }
}

#[tokio::test]
async fn malformed_cards_are_left_out() {
    let long = "x".repeat(2001);
    let mixed = json!([
        { "question": "Q", "answer": "A" }, { "question": "" }, "x", 5, null,
        { "question": " ", "answer": "A" }, { "question": 1, "answer": "A" },
        { "question": long, "answer": "A" },
    ]);
    assert_eq!(drafted(&mixed.to_string()).await, pairs(&[("Q", "A")]));
}

#[tokio::test]
async fn cards_are_capped_and_keep_their_order() {
    let many = (0..MAX_GENERATED_FLASHCARDS + 5)
        .map(|n| json!({ "question": format!("Q{n}"), "answer": "A" }));
    let model = Scripted::new(Value::from_iter(many).to_string());
    let note = note();
    let cards = draft_flashcards(&model, &note).await.unwrap();
    assert_eq!(cards.len(), MAX_GENERATED_FLASHCARDS);
    assert_eq!(cards[9].question, "Q9");
    assert!(cards.is_sorted_by(|a, b| a.created_at < b.created_at));
    assert!(cards.iter().all(|card| card.note_id == note.id));
    let (prompt, _) = model.asked();
    assert!(prompt.contains("Respond with ONLY a JSON array of objects, each {\"question\""));
}

#[tokio::test]
async fn summaries_are_trimmed() {
    let model = Scripted::new("  Ohm's law links V, I and R.  ");
    let summary = summarize(&model, &note()).await.unwrap();
    assert_eq!(summary, "Ohm's law links V, I and R.");
    let (prompt, message) = model.asked();
    assert!(prompt.starts_with("You are a study assistant"));
    assert_eq!(message, "Title: Ohm's Law\nType: theory\n\nV = I * R");
}

#[tokio::test]
async fn the_model_reads_the_code_and_its_result() {
    let mut note = note();
    note.content.code = Some("print(2+2)".to_owned());
    note.content.language = Some("python".to_owned());
    note.content.run_result = Some(json!({ "é": [1.0, "x".repeat(600)] }));
    let model = Scripted::new("summary");
    summarize(&model, &note).await.unwrap();
    let (_, message) = model.asked();
    let start = "Title: Ohm's Law\nType: theory\n\nV = I * R\n\nCode (python):\nprint(2+2)\n\n\
                 Run result: {\"\\u00e9\": [1.0, \"xxx";
    assert!(message.starts_with(start), "{message}");
    let result = message.split_once("Run result: ").unwrap().1;
    assert_eq!(result.len(), 500);

    note.content.body = "é".repeat(7000);
    let model = Scripted::new("summary");
    summarize(&model, &note).await.unwrap();
    assert_eq!(model.asked().1.chars().count(), 6000);
}

#[tokio::test]
async fn failures_of_the_model_are_passed_on() {
    let failure = ProviderError::Failed("openai error 500: x".to_owned());
    let model = Scripted {
        reply: Err(failure.clone()),
        asked: Mutex::default(),
    };
    assert_eq!(summarize(&model, &note()).await, Err(failure));
}
