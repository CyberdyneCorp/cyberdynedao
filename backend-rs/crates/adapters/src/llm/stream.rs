//! Reads the server-sent events of a streamed completion.

use std::collections::BTreeMap;

use cyberdyne_domain::ai_chat::llm::{LlmResponse, ProviderError, ToolCall};
use serde_json::Value;

use crate::web::{self, items, text};

/// Splits a byte stream into lines, wherever its chunks were cut.
#[derive(Default)]
pub struct Lines {
    pending: Vec<u8>,
}

impl Lines {
    /// The lines completed by `chunk`; `None` is the end, which completes the last one.
    pub fn push(&mut self, chunk: Option<&[u8]>) -> Vec<String> {
        self.pending.extend_from_slice(chunk.unwrap_or(b"\n"));
        let Some(end) = self.pending.iter().rposition(|byte| *byte == b'\n') else {
            return Vec::new();
        };
        let rest = self.pending.split_off(end + 1);
        let complete = std::mem::replace(&mut self.pending, rest);
        String::from_utf8_lossy(&complete)
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

/// Folds chunks into the whole answer.
pub struct Accumulator {
    answer: LlmResponse,
    /// Calls come in fragments: the first has the id and name, the others more arguments.
    calls: BTreeMap<i64, ToolCall>,
}

impl Accumulator {
    pub fn new(default_model: &str) -> Self {
        Self {
            answer: LlmResponse {
                model: default_model.to_owned(),
                ..LlmResponse::default()
            },
            calls: BTreeMap::new(),
        }
    }

    /// Returns the visible text the line adds, if any.
    pub fn feed_line(&mut self, line: &str) -> Result<Option<String>, ProviderError> {
        let data = line.strip_prefix("data:").map(str::trim);
        let Some(data) = data.filter(|data| !data.is_empty() && *data != "[DONE]") else {
            return Ok(None);
        };
        let chunk = web::parse(data).map_err(ProviderError::Unreadable)?;
        Ok(self.feed(&chunk))
    }

    fn feed(&mut self, chunk: &Value) -> Option<String> {
        if let Some(model) = chunk["model"].as_str().filter(|model| !model.is_empty()) {
            self.answer.model = model.to_owned();
        }
        if let Some(tokens) = chunk["usage"]["prompt_tokens"].as_i64() {
            self.answer.tokens_in = tokens;
        }
        if let Some(tokens) = chunk["usage"]["completion_tokens"].as_i64() {
            self.answer.tokens_out = tokens;
        }
        let delta = &items(&chunk["choices"]).first()?["delta"];
        for fragment in items(&delta["tool_calls"]) {
            self.feed_call(fragment);
        }
        let content = delta["content"].as_str().filter(|text| !text.is_empty())?;
        self.answer.content.push_str(content);
        Some(content.to_owned())
    }

    fn feed_call(&mut self, fragment: &Value) {
        let index = fragment["index"].as_i64().unwrap_or(0);
        let call = self.calls.entry(index).or_insert_with(|| ToolCall {
            id: String::new(),
            name: String::new(),
            arguments_json: String::new(),
        });
        let function = &fragment["function"];
        let (id, name) = (text(fragment, "id"), text(function, "name"));
        if !id.is_empty() {
            call.id = id;
        }
        if !name.is_empty() {
            call.name = name;
        }
        call.arguments_json.push_str(&text(function, "arguments"));
    }

    pub fn finish(mut self) -> LlmResponse {
        self.answer.tool_calls = self
            .calls
            .into_values()
            .map(|mut call| {
                if call.arguments_json.is_empty() {
                    call.arguments_json.push_str("{}");
                }
                call
            })
            .collect();
        self.answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_survive_any_cut() {
        let text = "data: é\r\n\ndata: b";
        for cut in 0..text.len() {
            let (start, end) = text.as_bytes().split_at(cut);
            let mut lines = Lines::default();
            let mut seen = lines.push(Some(start));
            seen.extend(lines.push(Some(end)));
            seen.extend(lines.push(None));
            assert_eq!(seen, ["data: é", "", "data: b"], "{cut}");
        }
    }
}
