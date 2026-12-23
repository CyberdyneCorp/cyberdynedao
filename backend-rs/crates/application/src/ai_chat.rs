//! The tutor: sessions, history, and turns that may call tools.

pub mod attachments;
pub mod history;
pub mod prompt;
pub mod tooling;
pub mod tools;
pub mod turn;

use std::sync::LazyLock;

use cyberdyne_domain::ai_chat::llm::ToolSchema;

use crate::sources::SOURCE_TOOLS;

pub const TUTOR_PROMPT: &str = include_str!("ai_chat/system_prompt.md");

pub static TUTOR_TOOLS: LazyLock<Vec<ToolSchema>> = LazyLock::new(|| {
    let mut tools = tooling::tool_schemas(include_str!("ai_chat/tools.json"));
    tools.extend(SOURCE_TOOLS.iter().cloned());
    tools
});
