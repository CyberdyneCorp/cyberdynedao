//! Reads the server-sent events of a streamed answer.

use cyberdyne_domain::ai_chat::llm::{LlmChunk, ProviderError};

use super::{broken_off, response_from_wire};
use crate::web::{self, text};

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

/// Reads one line; most events only repeat what others tell.
pub fn read_line(line: &str, default_model: &str) -> Result<Option<LlmChunk>, ProviderError> {
    let data = line.strip_prefix("data:").map(str::trim);
    let Some(data) = data.filter(|data| !data.is_empty() && *data != "[DONE]") else {
        return Ok(None);
    };
    let event = web::parse(data).map_err(ProviderError::Unreadable)?;
    match event["type"].as_str().unwrap_or("") {
        "response.output_text.delta" | "response.refusal.delta" => {
            let delta = text(&event, "delta");
            Ok((!delta.is_empty()).then_some(LlmChunk::Delta(delta)))
        }
        "response.completed" | "response.incomplete" | "response.failed" => {
            response_from_wire("openai", &event["response"], default_model)
                .map(|answer| Some(LlmChunk::Complete(answer)))
        }
        "error" => {
            let nested = &event["error"];
            let error = if nested.is_object() { nested } else { &event };
            Err(broken_off("openai", error))
        }
        _ => Ok(None),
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
