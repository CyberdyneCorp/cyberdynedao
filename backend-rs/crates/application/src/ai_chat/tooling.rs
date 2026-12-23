//! Running the tool calls of a model: their arguments, and results it can always read.

use async_trait::async_trait;
use cyberdyne_domain::ai_chat::llm::{ToolCall, ToolSchema};
use cyberdyne_domain::ai_chat::toolbox::ToolFailure;
use cyberdyne_domain::python_json;
use serde::Deserialize;
use serde_json::{Value, json};

pub type ToolOutcome = Result<Value, ToolFailure>;

/// The tools of one assistant, for one turn.
#[async_trait]
pub trait Toolset: Send {
    /// Always answers: a failure is reported to the model, never to the caller.
    async fn run(&mut self, call: &ToolCall) -> String;
}

/// A result telling the model what is wrong with its call.
pub fn refusal(reason: &str) -> ToolOutcome {
    Ok(json!({ "error": reason }))
}

/// `None` is a tool that does not exist.
pub fn answer(tool: &str, outcome: Option<ToolOutcome>) -> String {
    python_json::dumps(&match outcome {
        Some(Ok(result)) => result,
        Some(Err(ToolFailure(detail))) => {
            tracing::error!(tool, detail, "tool failed");
            json!({"error": "tool_failed", "detail": detail})
        }
        None => json!({"error": "unknown_tool", "tool": tool}),
    })
}

/// Arguments as the model wrote them, which may not follow the schema it was given.
pub struct Arguments(Value);

impl Arguments {
    /// `None` when the text is not JSON.
    pub fn parse(text: &str) -> Option<Self> {
        let text = if text.is_empty() { "{}" } else { text };
        serde_json::from_str(text).ok().map(Self)
    }

    pub fn empty() -> Self {
        Self(json!({}))
    }

    pub fn is_object(&self) -> bool {
        self.0.is_object()
    }

    pub fn get(&self, name: &str) -> Result<Option<&Value>, ToolFailure> {
        match &self.0 {
            Value::Object(fields) => Ok(fields.get(name)),
            other => Err(no_attribute(other, "get")),
        }
    }

    /// Empty when absent.
    pub fn text(&self, name: &str) -> Result<&str, ToolFailure> {
        match self.get(name)? {
            None => Ok(""),
            Some(Value::String(text)) => Ok(text),
            Some(other) => Err(no_attribute(other, "strip")),
        }
    }

    /// `None` when absent, null or empty.
    pub fn optional_text(&self, name: &str) -> Result<Option<&str>, ToolFailure> {
        match self.get(name)? {
            Some(Value::Null) => Ok(None),
            _ => Ok(Some(self.text(name)?).filter(|text| !text.is_empty())),
        }
    }

    /// Whatever was sent, as text.
    pub fn loose_text(&self, name: &str) -> Result<String, ToolFailure> {
        Ok(match self.get(name)? {
            None | Some(Value::Null | Value::Bool(false)) => String::new(),
            Some(Value::String(text)) => text.clone(),
            Some(other) => python_json::dumps(other),
        })
    }

    pub fn is_set(&self, name: &str) -> Result<bool, ToolFailure> {
        Ok(match self.get(name)? {
            None | Some(Value::Null) => false,
            Some(Value::Bool(flag)) => *flag,
            Some(Value::Number(number)) => number.as_f64() != Some(0.0),
            Some(Value::String(text)) => !text.is_empty(),
            Some(Value::Array(items)) => !items.is_empty(),
            Some(Value::Object(fields)) => !fields.is_empty(),
        })
    }
}

/// Existing transcripts word a wrongly typed argument this way.
fn no_attribute(value: &Value, attribute: &str) -> ToolFailure {
    let kind = match value {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(number) if number.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    };
    ToolFailure(format!("'{kind}' object has no attribute '{attribute}'"))
}

#[derive(Deserialize)]
struct Declaration {
    name: String,
    description: String,
    parameters: Value,
}

/// Reads tool declarations shipped with the crate.
#[allow(clippy::expect_used, reason = "the files are part of the program")]
pub(crate) fn tool_schemas(declarations: &str) -> Vec<ToolSchema> {
    let declarations: Vec<Declaration> =
        serde_json::from_str(declarations).expect("tool declarations are valid");
    declarations
        .into_iter()
        .map(|tool| ToolSchema {
            name: tool.name,
            description: tool.description,
            parameters: tool.parameters,
        })
        .collect()
}
