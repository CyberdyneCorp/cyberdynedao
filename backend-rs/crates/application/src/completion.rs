//! Asking a language model for a text, outside any conversation.

use cyberdyne_domain::ai_chat::ChatMessage;
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmRequest, ProviderError};
use uuid::Uuid;

pub(crate) async fn ask(
    model: &dyn ChatModel,
    system_prompt: &str,
    prompt: &str,
) -> Result<String, ProviderError> {
    let messages = [ChatMessage::user(Uuid::new_v4(), prompt, Vec::new())];
    let request = LlmRequest {
        system_prompt,
        messages: &messages,
        tools: &[],
    };
    Ok(model.complete(request).await?.content)
}
