use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::ai_chat::attachments::AttachmentRef;
use cyberdyne_domain::ai_chat::llm::ToolCall;
use cyberdyne_domain::ai_chat::{ChatError, ChatMessage, ChatRepository, ChatSession, MessageKey};
use cyberdyne_domain::storage::StorageError;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::types::Json;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::json_text;

pub struct PgChatRepository(pub PgPool);

#[derive(Deserialize)]
struct StoredCall {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    arguments_json: String,
}

#[derive(Deserialize)]
struct StoredAttachment {
    id: Uuid,
    #[serde(default)]
    filename: String,
    #[serde(default, rename = "contentType")]
    content_type: String,
}

#[derive(FromRow)]
struct Row {
    id: Uuid,
    session_id: Uuid,
    role: String,
    content: String,
    tool_calls: Json<Vec<StoredCall>>,
    attachments: Option<Json<Option<Vec<StoredAttachment>>>>,
    tool_call_id: Option<String>,
    tokens_in: i32,
    tokens_out: i32,
    model: Option<String>,
    created_at: DateTime<Utc>,
}

impl TryFrom<Row> for ChatMessage {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        let calls = row.tool_calls.0.into_iter().map(|call| ToolCall {
            id: call.id,
            name: call.name,
            arguments_json: call.arguments_json,
        });
        let attachments = row.attachments.and_then(|stored| stored.0);
        let attachments = attachments.into_iter().flatten().map(|file| AttachmentRef {
            id: file.id,
            filename: file.filename,
            content_type: file.content_type,
        });
        Ok(Self {
            id: row.id,
            session_id: row.session_id,
            role: row.role.parse().map_err(StorageError::new)?,
            content: row.content,
            tool_calls: calls.collect(),
            tool_call_id: row.tool_call_id,
            tokens_in: row.tokens_in.into(),
            tokens_out: row.tokens_out.into(),
            model: row.model,
            attachments: attachments.collect(),
            created_at: row.created_at,
            provider_output: Vec::new(),
        })
    }
}

async fn insert(db: &mut PgConnection, message: &ChatMessage) -> Result<(), sqlx::Error> {
    let calls = message.tool_calls.iter().map(
        |call| json!({"id": call.id, "name": call.name, "arguments_json": call.arguments_json}),
    );
    let attachments = message.attachments.iter().map(
        |file| json!({"id": file.id, "filename": file.filename, "contentType": file.content_type}),
    );
    let attachments: Vec<Value> = attachments.collect();
    let attachments = Some(attachments).filter(|files| !files.is_empty());
    sqlx::query(
        "INSERT INTO chat_messages (id, session_id, role, content, tool_calls, attachments,
                                    tool_call_id, tokens_in, tokens_out, model, created_at)
         VALUES ($1, $2, $3, $4, $5::json, $6::json, $7, $8, $9, $10, $11)",
    )
    .bind(message.id)
    .bind(message.session_id)
    .bind(message.role.to_string())
    .bind(&message.content)
    .bind(json_text(calls.collect::<Value>()))
    .bind(json_text(json!(attachments)))
    .bind(&message.tool_call_id)
    .bind(message.tokens_in)
    .bind(message.tokens_out)
    .bind(&message.model)
    .bind(message.created_at)
    .execute(db)
    .await
    .map(drop)
}

impl PgChatRepository {
    async fn append_all(&self, messages: &[ChatMessage]) -> Result<(), sqlx::Error> {
        let mut transaction = self.0.begin().await?;
        for message in messages {
            insert(&mut transaction, message).await?;
        }
        if let Some(last) = messages.last() {
            sqlx::query("UPDATE chat_sessions SET last_message_at = $2 WHERE id = $1")
                .bind(last.session_id)
                .bind(last.created_at)
                .execute(&mut *transaction)
                .await?;
        }
        transaction.commit().await
    }
}

#[async_trait]
impl ChatRepository for PgChatRepository {
    async fn save_session(&self, session: &ChatSession) -> Result<(), ChatError> {
        sqlx::query("INSERT INTO chat_sessions (id, user_id, created_at) VALUES ($1, $2, $3)")
            .bind(session.id)
            .bind(session.user_id)
            .bind(session.created_at)
            .execute(&self.0)
            .await
            .map_err(StorageError::new)?;
        Ok(())
    }

    async fn get_session(&self, id: Uuid) -> Result<ChatSession, ChatError> {
        let row: Option<(Option<Uuid>, DateTime<Utc>)> =
            sqlx::query_as("SELECT user_id, created_at FROM chat_sessions WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.0)
                .await
                .map_err(StorageError::new)?;
        let (user_id, created_at) = row.ok_or(ChatError::SessionNotFound(id))?;
        Ok(ChatSession {
            id,
            user_id,
            created_at,
        })
    }

    async fn append(&self, messages: &[ChatMessage]) -> Result<(), ChatError> {
        Ok(self.append_all(messages).await.map_err(StorageError::new)?)
    }

    async fn list_messages(
        &self,
        session_id: Uuid,
        limit: Option<i64>,
        before: Option<MessageKey>,
    ) -> Result<Vec<ChatMessage>, ChatError> {
        let (before, before_id) = before.unzip();
        // `LIMIT NULL` is no limit.
        let mut rows: Vec<Row> = sqlx::query_as(
            "SELECT * FROM chat_messages
             WHERE session_id = $1
               AND ($2::timestamptz IS NULL OR (created_at, id) < ($2, $3::uuid))
             ORDER BY created_at DESC, id DESC LIMIT $4",
        )
        .bind(session_id)
        .bind(before)
        .bind(before_id)
        .bind(limit)
        .fetch_all(&self.0)
        .await
        .map_err(StorageError::new)?;
        rows.reverse();
        let messages: Result<_, StorageError> = rows.into_iter().map(TryInto::try_into).collect();
        Ok(messages?)
    }
}
