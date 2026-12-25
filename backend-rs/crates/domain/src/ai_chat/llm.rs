//! Language, vision and embedding models. Any context may use these ports.

use async_trait::async_trait;
use futures_core::stream::BoxStream;
use serde_json::Value;

use super::ChatMessage;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProviderError {
    /// The model could not be reached, or refused.
    #[error("{0}")]
    Failed(String),
    /// It answered something that cannot be understood.
    #[error("{0}")]
    Unreadable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    /// Assigned by the provider.
    pub id: String,
    pub name: String,
    pub arguments_json: String,
}

/// A function the model may ask for.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolSchema {
    pub name: String,
    pub description: String,
    /// JSON Schema of the arguments.
    pub parameters: Value,
}

/// One inference: a final answer, or tool calls to run before asking again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LlmResponse {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub tokens_in: i64,
    pub tokens_out: i64,
    pub model: String,
    /// The answer in the provider's own format, to give back while its turn lasts.
    pub provider_output: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlmChunk {
    /// Text to append to the visible answer.
    Delta(String),
    /// The last chunk: the whole answer.
    Complete(LlmResponse),
}

#[derive(Debug, Clone, Copy)]
pub struct LlmRequest<'a> {
    pub system_prompt: &'a str,
    pub messages: &'a [ChatMessage],
    pub tools: &'a [ToolSchema],
}

#[async_trait]
pub trait ChatModel: Send + Sync {
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError>;

    /// Dropping the stream stops the inference.
    fn stream<'a>(
        &'a self,
        request: LlmRequest<'a>,
    ) -> BoxStream<'a, Result<LlmChunk, ProviderError>>;
}

#[async_trait]
pub trait VisionModel: Send + Sync {
    async fn describe_image(
        &self,
        image: &[u8],
        content_type: &str,
        prompt: &str,
    ) -> Result<String, ProviderError>;
}

#[async_trait]
pub trait EmbeddingModel: Send + Sync {
    /// One vector per text, in order, all of the same size.
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f64>>, ProviderError>;
}
