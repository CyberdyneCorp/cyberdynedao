//! Language, vision and embedding models over the OpenAI API, and their offline stand-ins.

pub mod offline;
mod stream;

use async_stream::try_stream;
use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cyberdyne_domain::ai_chat::llm::{
    ChatModel, EmbeddingModel, LlmChunk, LlmRequest, LlmResponse, ProviderError, ToolCall,
    ToolSchema, VisionModel,
};
use cyberdyne_domain::ai_chat::{ChatMessage, ChatRole};
use cyberdyne_domain::text::head;
use futures_core::stream::BoxStream;
use futures_util::StreamExt;
use reqwest::{Client, RequestBuilder};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::settings::Secret;
use crate::web::{self, TransportError, items, text};
use stream::{Lines, read_line};

/// The endpoint accepts at most 2048 texts in one request.
const EMBEDDING_BATCH: usize = 1000;
const REFUSAL_CHARS: usize = 500;

/// Whether the model takes a reasoning effort; the others refuse a request that has it.
pub fn supports_reasoning_effort(model: &str) -> bool {
    let model = model.to_lowercase();
    let answers_at_once = ["gpt-3", "gpt-4"]
        .iter()
        .any(|family| model.starts_with(family));
    !answers_at_once && !model.contains("chat")
}

/// An account of an OpenAI-compatible API.
#[derive(Clone)]
pub struct OpenAi {
    http: Client,
    base_url: String,
    api_key: Secret,
}

impl OpenAi {
    pub fn new(http: Client, base_url: &str, api_key: Secret) -> Self {
        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_owned(),
            api_key,
        }
    }

    pub fn chat(&self, model: &str, reasoning_effort: &str) -> OpenAiChat {
        OpenAiChat {
            api: self.clone(),
            model: ModelChoice::new(model, reasoning_effort),
        }
    }

    pub fn vision(&self, model: &str, reasoning_effort: &str) -> OpenAiVision {
        OpenAiVision {
            api: self.clone(),
            model: ModelChoice::new(model, reasoning_effort),
        }
    }

    pub fn embeddings(&self, model: &str) -> OpenAiEmbeddings {
        OpenAiEmbeddings {
            api: self.clone(),
            model: model.to_owned(),
        }
    }

    fn post(&self, path: &str, body: &Value) -> RequestBuilder {
        self.http
            .post(format!("{}{path}", self.base_url))
            .bearer_auth(self.api_key.expose())
            .json(body)
    }
}

/// Reasoning models bill the thinking that nobody sees, so they are asked for little of it.
struct ModelChoice {
    name: String,
    reasoning_effort: Option<String>,
}

impl ModelChoice {
    fn new(name: &str, reasoning_effort: &str) -> Self {
        let sent = !reasoning_effort.is_empty() && supports_reasoning_effort(name);
        Self {
            name: name.to_owned(),
            reasoning_effort: sent.then(|| reasoning_effort.to_owned()),
        }
    }

    /// Nothing is kept at the provider, so every request has the whole conversation.
    fn body(&self, input: Vec<Value>) -> Value {
        let mut body = json!({"model": self.name, "input": input, "store": false});
        if let Some(effort) = &self.reasoning_effort {
            body["reasoning"] = json!({"effort": effort});
        }
        body
    }
}

/// `service` names the endpoint in messages.
fn refused(service: &str, status: u16, body: &str) -> ProviderError {
    let reason = head(body, REFUSAL_CHARS);
    ProviderError::Failed(format!("{service} error {status}: {reason}"))
}

fn unreached(service: &str, error: &TransportError) -> ProviderError {
    ProviderError::Failed(format!("{service} transport error: {}", error.repr()))
}

/// Calls once, and reads a JSON answer.
async fn ask(service: &str, request: RequestBuilder) -> Result<Value, ProviderError> {
    let answer = web::send(request)
        .await
        .map_err(|error| unreached(service, &error))?;
    if answer.failed() {
        return Err(refused(service, answer.status.as_u16(), &answer.text));
    }
    answer.json().map_err(ProviderError::Unreadable)
}

pub struct OpenAiChat {
    api: OpenAi,
    model: ModelChoice,
}

impl OpenAiChat {
    fn body(&self, request: LlmRequest<'_>) -> Value {
        let input = request.messages.iter().flat_map(message_to_wire).collect();
        let mut body = self.model.body(input);
        body["instructions"] = json!(request.system_prompt);
        if !request.tools.is_empty() {
            body["tools"] = request.tools.iter().map(tool_to_wire).collect();
        }
        body
    }
}

/// An answer of this turn goes back as it came: the model needs its own reasoning to go on
/// after a tool. Older ones are told by their text and calls.
fn message_to_wire(message: &ChatMessage) -> Vec<Value> {
    if message.role == ChatRole::Tool {
        let call = message.tool_call_id.as_deref().unwrap_or("");
        return vec![json!({
            "type": "function_call_output",
            "call_id": call,
            "output": message.content,
        })];
    }
    if !message.provider_output.is_empty() {
        return message.provider_output.clone();
    }
    let calls = message.tool_calls.iter().map(call_to_wire);
    let text = json!({"role": message.role.to_string(), "content": message.content});
    let has_text = !message.content.is_empty() || message.tool_calls.is_empty();
    has_text.then_some(text).into_iter().chain(calls).collect()
}

fn call_to_wire(call: &ToolCall) -> Value {
    json!({
        "type": "function_call",
        "call_id": call.id,
        "name": call.name,
        "arguments": call.arguments_json,
    })
}

/// Strict tools have no optional arguments: the model would fill them with empty texts.
fn tool_to_wire(tool: &ToolSchema) -> Value {
    json!({
        "type": "function",
        "name": tool.name,
        "description": tool.description,
        "parameters": tool.parameters,
        "strict": false,
    })
}

fn response_from_wire(
    service: &str,
    body: &Value,
    default_model: &str,
) -> Result<LlmResponse, ProviderError> {
    if body["status"] == "failed" {
        return Err(broken_off(service, &body["error"]));
    }
    let output = items(&body["output"]);
    let of_type = |kind: &'static str| output.iter().filter(move |item| item["type"] == kind);
    let content = of_type("message")
        .flat_map(|message| items(&message["content"]))
        .map(|part| match part["type"].as_str() {
            Some("refusal") => text(part, "refusal"),
            _ => text(part, "text"),
        })
        .collect();
    let tool_calls = of_type("function_call")
        .map(|call| ToolCall {
            id: text(call, "call_id"),
            name: text(call, "name"),
            arguments_json: call["arguments"]
                .as_str()
                .filter(|arguments| !arguments.is_empty())
                .unwrap_or("{}")
                .to_owned(),
        })
        .collect();
    Ok(LlmResponse {
        content,
        tool_calls,
        tokens_in: body["usage"]["input_tokens"].as_i64().unwrap_or(0),
        tokens_out: body["usage"]["output_tokens"].as_i64().unwrap_or(0),
        model: body["model"].as_str().unwrap_or(default_model).to_owned(),
        provider_output: output.to_vec(),
    })
}

/// The provider accepted the request, but gave up on the answer.
fn broken_off(service: &str, error: &Value) -> ProviderError {
    let reason = error["message"].as_str().unwrap_or("no reason given");
    ProviderError::Failed(format!(
        "{service} gave up: {}",
        head(reason, REFUSAL_CHARS)
    ))
}

#[async_trait]
impl ChatModel for OpenAiChat {
    /// Tries a second time when the connection fails, which a dropped idle connection does.
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        let body = self.body(request);
        let call = || web::send(self.api.post("/responses", &body));
        let answer = match call().await {
            Ok(answer) => answer,
            Err(_) => call().await.map_err(|error| unreached("openai", &error))?,
        };
        if answer.failed() {
            return Err(refused("openai", answer.status.as_u16(), &answer.text));
        }
        let body = answer.json().map_err(ProviderError::Unreadable)?;
        response_from_wire("openai", &body, &self.model.name)
    }

    fn stream<'a>(
        &'a self,
        request: LlmRequest<'a>,
    ) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        let mut body = self.body(request);
        body["stream"] = json!(true);
        let lost = |error: reqwest::Error| unreached("openai", &error.into());
        try_stream! {
            let request = self.api.post("/responses", &body);
            let response = request.send().await.map_err(lost)?;
            let status = response.status().as_u16();
            if status >= 400 {
                let reason = response.text().await.map_err(lost)?;
                Err(refused("openai", status, &reason))?;
                return;
            }
            let mut lines = Lines::default();
            let mut bytes = response.bytes_stream();
            loop {
                let received = bytes.next().await.transpose().map_err(lost)?;
                let ended = received.is_none();
                for line in lines.push(received.as_deref()) {
                    match read_line(&line, &self.model.name)? {
                        Some(LlmChunk::Complete(answer)) => {
                            yield LlmChunk::Complete(answer);
                            return;
                        }
                        Some(delta) => yield delta,
                        None => {}
                    }
                }
                if ended {
                    break;
                }
            }
            Err(ProviderError::Failed("openai cut the answer short".to_owned()))?;
        }
        .boxed()
    }
}

pub struct OpenAiVision {
    api: OpenAi,
    model: ModelChoice,
}

#[async_trait]
impl VisionModel for OpenAiVision {
    async fn describe_image(
        &self,
        image: &[u8],
        content_type: &str,
        prompt: &str,
    ) -> Result<String, ProviderError> {
        const SERVICE: &str = "openai vision";
        let url = format!("data:{content_type};base64,{}", STANDARD.encode(image));
        let body = self.model.body(vec![json!({
            "role": "user",
            "content": [
                {"type": "input_text", "text": prompt},
                {"type": "input_image", "image_url": url},
            ],
        })]);
        let request = self.api.post("/responses", &body);
        let answer = ask(SERVICE, request).await?;
        Ok(response_from_wire(SERVICE, &answer, &self.model.name)?.content)
    }
}

pub struct OpenAiEmbeddings {
    api: OpenAi,
    model: String,
}

#[derive(Deserialize)]
struct Vectors {
    #[serde(default)]
    data: Vec<Vector>,
}

#[derive(Deserialize)]
struct Vector {
    #[serde(default)]
    index: i64,
    #[serde(default)]
    embedding: Vec<f64>,
}

impl OpenAiEmbeddings {
    async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f64>>, ProviderError> {
        const SERVICE: &str = "openai embeddings";
        let body = json!({"model": self.model, "input": texts});
        let answer = web::send(self.api.post("/embeddings", &body))
            .await
            .map_err(|error| unreached(SERVICE, &error))?;
        if answer.failed() {
            return Err(refused(SERVICE, answer.status.as_u16(), &answer.text));
        }
        // A batch is a million numbers or more.
        let parsing = tokio::task::spawn_blocking(move || {
            let mut vectors: Vectors = serde_json::from_str(&answer.text)?;
            vectors.data.sort_by_key(|vector| vector.index);
            Ok::<_, serde_json::Error>(vectors.data.into_iter().map(|v| v.embedding).collect())
        });
        parsing
            .await
            .map_err(|error| ProviderError::Unreadable(error.to_string()))?
            .map_err(|error| ProviderError::Unreadable(error.to_string()))
    }
}

#[async_trait]
impl EmbeddingModel for OpenAiEmbeddings {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f64>>, ProviderError> {
        let mut vectors = Vec::with_capacity(texts.len());
        for batch in texts.chunks(EMBEDDING_BATCH) {
            vectors.extend(self.embed_batch(batch).await?);
        }
        Ok(vectors)
    }
}
