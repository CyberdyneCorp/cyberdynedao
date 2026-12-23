use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;

use async_trait::async_trait;
use cyberdyne_domain::ai_chat::llm::{
    ChatModel, LlmChunk, LlmRequest, LlmResponse, ProviderError, ToolCall, VisionModel,
};
use cyberdyne_domain::auth_identity::{UserProfile, UserProfilePort};
use cyberdyne_testkit::MemoryStorage;
use futures_core::stream::BoxStream;
use futures_util::{StreamExt, stream};
use sqlx::PgPool;

pub type Reply = Result<LlmResponse, ProviderError>;

pub fn says(content: &str) -> Reply {
    Ok(LlmResponse {
        content: content.to_owned(),
        model: "fake".to_owned(),
        ..LlmResponse::default()
    })
}

pub fn calls(tool: &str, arguments: serde_json::Value) -> Reply {
    let call = ToolCall {
        id: "t1".to_owned(),
        name: tool.to_owned(),
        arguments_json: arguments.to_string(),
    };
    Ok(LlmResponse {
        tool_calls: vec![call],
        model: "fake".to_owned(),
        ..LlmResponse::default()
    })
}

/// Plays its replies in order, then repeats the last one. Remembers what it was told.
pub struct Scripted {
    replies: Mutex<VecDeque<Reply>>,
    pub prompts: Mutex<Vec<String>>,
}

impl Scripted {
    pub fn new(replies: impl IntoIterator<Item = Reply>) -> Arc<Self> {
        Arc::new(Self {
            replies: Mutex::new(replies.into_iter().collect()),
            prompts: Mutex::default(),
        })
    }

    fn next(&self, request: LlmRequest<'_>) -> Reply {
        let prompt = request.system_prompt.to_owned();
        self.prompts.lock().unwrap().push(prompt);
        let mut replies = self.replies.lock().unwrap();
        match replies.len() {
            1 => replies[0].clone(),
            _ => replies.pop_front().unwrap(),
        }
    }
}

#[async_trait]
impl ChatModel for Scripted {
    async fn complete(&self, request: LlmRequest<'_>) -> Reply {
        self.next(request)
    }

    fn stream<'a>(
        &'a self,
        request: LlmRequest<'a>,
    ) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        let answer = match self.next(request) {
            Ok(answer) => answer,
            Err(error) => return stream::iter([Err(error)]).boxed(),
        };
        let words = answer.content.split_inclusive(' ').map(str::to_owned);
        let mut chunks: Vec<_> = words.map(|word| Ok(LlmChunk::Delta(word))).collect();
        chunks.push(Ok(LlmChunk::Complete(answer)));
        stream::iter(chunks).boxed()
    }
}

/// Reads the same text in every image.
pub struct Sees(pub &'static str);

#[async_trait]
impl VisionModel for Sees {
    async fn describe_image(&self, _: &[u8], _: &str, _: &str) -> Result<String, ProviderError> {
        Ok(self.0.to_owned())
    }
}

/// Uses counted so far, of every meter.
pub async fn used(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT coalesce(sum(count), 0)::bigint FROM usage_counters")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Uploads holding one file.
pub fn holding(path: &str, content: &str) -> Arc<MemoryStorage> {
    let files = [(path.to_owned(), content.as_bytes().to_vec())];
    Arc::new(MemoryStorage(Mutex::new(files.into())))
}

/// Knows the profile of every `role:<uuid>` token.
pub struct Profiles;

#[async_trait]
impl UserProfilePort for Profiles {
    async fn get_profile(&self, token: &str) -> Option<UserProfile> {
        Some(UserProfile {
            user_id: token.split_once(':')?.1.parse().ok()?,
            email: Some("ada@example.com".to_owned()),
            wallet_address: None,
            organization_id: None,
            is_email_verified: true,
            is_admin: false,
        })
    }
}
