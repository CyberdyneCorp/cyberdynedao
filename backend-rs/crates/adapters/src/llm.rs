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
use stream::{Accumulator, Lines};

/// The endpoint accepts at most 2048 texts in one request.
const EMBEDDING_BATCH: usize = 1000;
const REFUSAL_CHARS: usize = 500;

/// Whether the model takes `reasoning_effort`; the others refuse a request that has it.
pub fn supports_reasoning_effort(model: &str) -> bool {
    let model = model.to_lowercase();
    if model.starts_with("gpt-5") && !model.contains("chat") {
        return true;
    }
    ["o1", "o3", "o4"]
        .iter()
        .any(|family| model.starts_with(family))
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

    fn body(&self, messages: Vec<Value>) -> Value {
        let mut body = json!({"model": self.name, "messages": messages});
        if let Some(effort) = &self.reasoning_effort {
            body["reasoning_effort"] = json!(effort);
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
        let system = json!({"role": "system", "content": request.system_prompt});
        let messages = std::iter::once(system)
            .chain(request.messages.iter().map(message_to_wire))
            .collect();
        let mut body = self.model.body(messages);
        if !request.tools.is_empty() {
            body["tools"] = request.tools.iter().map(tool_to_wire).collect();
        }
        body
    }
}

fn message_to_wire(message: &ChatMessage) -> Value {
    if message.role == ChatRole::Tool {
        let call = message.tool_call_id.as_deref().unwrap_or("");
        return json!({"role": "tool", "tool_call_id": call, "content": message.content});
    }
    let mut wire = json!({"role": message.role.to_string(), "content": message.content});
    if message.role == ChatRole::Assistant && !message.tool_calls.is_empty() {
        wire["tool_calls"] = message.tool_calls.iter().map(call_to_wire).collect();
    }
    wire
}

fn call_to_wire(call: &ToolCall) -> Value {
    json!({
        "id": call.id,
        "type": "function",
        "function": {"name": call.name, "arguments": call.arguments_json},
    })
}

fn tool_to_wire(tool: &ToolSchema) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": tool.name,
            "description": tool.description,
            "parameters": tool.parameters,
        },
    })
}

fn response_from_wire(body: &Value, default_model: &str) -> LlmResponse {
    let Some(choice) = items(&body["choices"]).first() else {
        return LlmResponse {
            model: default_model.to_owned(),
            ..LlmResponse::default()
        };
    };
    let message = &choice["message"];
    let tool_calls = items(&message["tool_calls"])
        .iter()
        .map(|call| ToolCall {
            id: text(call, "id"),
            name: text(&call["function"], "name"),
            arguments_json: call["function"]["arguments"]
                .as_str()
                .unwrap_or("{}")
                .to_owned(),
        })
        .collect();
    LlmResponse {
        content: text(message, "content"),
        tool_calls,
        tokens_in: body["usage"]["prompt_tokens"].as_i64().unwrap_or(0),
        tokens_out: body["usage"]["completion_tokens"].as_i64().unwrap_or(0),
        model: body["model"].as_str().unwrap_or(default_model).to_owned(),
    }
}

#[async_trait]
impl ChatModel for OpenAiChat {
    /// Tries a second time when the connection fails, which a dropped idle connection does.
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        let body = self.body(request);
        let call = || web::send(self.api.post("/chat/completions", &body));
        let answer = match call().await {
            Ok(answer) => answer,
            Err(_) => call().await.map_err(|error| unreached("openai", &error))?,
        };
        if answer.failed() {
            return Err(refused("openai", answer.status.as_u16(), &answer.text));
        }
        let body = answer.json().map_err(ProviderError::Unreadable)?;
        Ok(response_from_wire(&body, &self.model.name))
    }

    fn stream<'a>(
        &'a self,
        request: LlmRequest<'a>,
    ) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        let mut body = self.body(request);
        body["stream"] = json!(true);
        // Without this, streams do not tell the tokens used.
        body["stream_options"] = json!({"include_usage": true});
        let lost = |error: reqwest::Error| unreached("openai", &error.into());
        try_stream! {
            let request = self.api.post("/chat/completions", &body);
            let response = request.send().await.map_err(lost)?;
            let status = response.status().as_u16();
            if status >= 400 {
                let reason = response.text().await.map_err(lost)?;
                Err(refused("openai", status, &reason))?;
                return;
            }
            let mut accumulator = Accumulator::new(&self.model.name);
            let mut lines = Lines::default();
            let mut bytes = response.bytes_stream();
            loop {
                let received = bytes.next().await.transpose().map_err(lost)?;
                let ended = received.is_none();
                for line in lines.push(received.as_deref()) {
                    if let Some(delta) = accumulator.feed_line(&line)? {
                        yield LlmChunk::Delta(delta);
                    }
                }
                if ended {
                    break;
                }
            }
            yield LlmChunk::Complete(accumulator.finish());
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
        let url = format!("data:{content_type};base64,{}", STANDARD.encode(image));
        let body = self.model.body(vec![json!({
            "role": "user",
            "content": [
                {"type": "text", "text": prompt},
                {"type": "image_url", "image_url": {"url": url}},
            ],
        })]);
        let request = self.api.post("/chat/completions", &body);
        let answer = ask("openai vision", request).await?;
        Ok(text(&answer["choices"][0]["message"], "content"))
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
