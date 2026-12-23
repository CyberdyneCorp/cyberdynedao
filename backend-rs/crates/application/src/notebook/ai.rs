//! What a language model makes of a note: flashcards and a summary.
//!
//! These only ask the model. Callers store the result afterwards, so that no transaction stays
//! open while it is thinking.

use chrono::{TimeDelta, Utc};
use cyberdyne_domain::ai_chat::ChatMessage;
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmRequest, ProviderError};
use cyberdyne_domain::notebook::{Flashcard, Note};
use cyberdyne_domain::python_json::dumps;
use cyberdyne_domain::text::head;
use serde_json::Value;
use uuid::Uuid;

pub const MAX_GENERATED_FLASHCARDS: usize = 10;
const MAX_CONTEXT_CHARS: usize = 6000;
const MAX_RESULT_CHARS: usize = 500;

const FLASHCARD_PROMPT: &str = "You are a study-aid generator for Cyberdyne Academy. From the \
    learner's note, write concise self-test flashcards. Respond with ONLY a JSON array of \
    objects, each {\"question\": \"...\", \"answer\": \"...\"} — no prose, no code fences. Keep \
    each question and answer to one or two sentences.";

const SUMMARY_PROMPT: &str = "You are a study assistant for Cyberdyne Academy. Summarize the \
    learner's note in 2-3 plain sentences capturing the key idea. Output only the summary text.";

/// Leaves out cards that are empty or too long, and is empty when the answer has none.
pub async fn draft_flashcards(
    model: &dyn ChatModel,
    note: &Note,
) -> Result<Vec<Flashcard>, ProviderError> {
    let answer = ask(model, FLASHCARD_PROMPT, note).await?;
    let now = Utc::now();
    let cards = parse_flashcards(&answer)
        .into_iter()
        .take(MAX_GENERATED_FLASHCARDS)
        .zip(0..)
        // Cards are listed by creation time, so each gets its own.
        .filter_map(|((question, answer), place)| {
            let created_at = now + TimeDelta::microseconds(place);
            Flashcard::new(note.id, &question, &answer, created_at).ok()
        });
    Ok(cards.collect())
}

pub async fn summarize(model: &dyn ChatModel, note: &Note) -> Result<String, ProviderError> {
    Ok(ask(model, SUMMARY_PROMPT, note).await?.trim().to_owned())
}

async fn ask(
    model: &dyn ChatModel,
    system_prompt: &str,
    note: &Note,
) -> Result<String, ProviderError> {
    let message = ChatMessage::user(Uuid::new_v4(), &describe(note), Vec::new());
    let request = LlmRequest {
        system_prompt,
        messages: &[message],
        tools: &[],
    };
    Ok(model.complete(request).await?.content)
}

/// The note as the model reads it, with its code and the start of the run's result.
fn describe(note: &Note) -> String {
    let content = &note.content;
    let mut text = format!(
        "Title: {}\nType: {}\n\n{}",
        content.title, content.kind, content.body
    );
    if let Some(code) = content.code.as_deref().filter(|code| !code.is_empty()) {
        let language = content.language.as_deref().unwrap_or_default();
        text.push_str(&format!("\n\nCode ({language}):\n{code}"));
    }
    let result = content.run_result.as_ref().filter(|result| {
        let fields = result.as_object();
        fields.is_some_and(|fields| !fields.is_empty())
    });
    if let Some(result) = result {
        let result = dumps(result);
        text.push_str(&format!(
            "\n\nRun result: {}",
            head(&result, MAX_RESULT_CHARS)
        ));
    }
    head(&text, MAX_CONTEXT_CHARS).to_owned()
}

/// Reads question and answer pairs; none when the answer is not a JSON array of cards.
fn parse_flashcards(answer: &str) -> Vec<(String, String)> {
    let Ok(Value::Array(items)) = serde_json::from_str(without_fence(answer)) else {
        return Vec::new();
    };
    let field = |item: &Value, name| {
        let text = item[name].as_str()?;
        (!text.trim().is_empty()).then(|| text.to_owned())
    };
    items
        .iter()
        .filter_map(|item| Some((field(item, "question")?, field(item, "answer")?)))
        .collect()
}

/// Models sometimes wrap the JSON in a Markdown code block.
fn without_fence(answer: &str) -> &str {
    let answer = answer.trim();
    let Some(fenced) = answer.strip_prefix("```") else {
        return answer;
    };
    let inside = fenced.split_once('\n').map_or(fenced, |(_, rest)| rest);
    let inside = inside.trim_end();
    inside.strip_suffix("```").unwrap_or(inside).trim()
}
