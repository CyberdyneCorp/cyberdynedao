use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::leads::{Ask, AskError, AskEvent, AskFilter, AskRepository};
use cyberdyne_domain::storage::StorageError;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{FromRow, Postgres, QueryBuilder};
use uuid::Uuid;

use super::{json_text, known};
use crate::database::UnitOfWork;

pub struct PgAskRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    channel: String,
    name: String,
    email: String,
    body: String,
    product_slug: Option<String>,
    source_url: Option<String>,
    status: String,
    owner_user_id: Option<Uuid>,
    notes_md: String,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct EventRow {
    id: Uuid,
    kind: String,
    by_user_id: Option<Uuid>,
    payload: Json<Value>,
    at: DateTime<Utc>,
}

impl TryFrom<Row> for Ask {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            channel: known(&row.channel)?,
            name: row.name,
            email: row.email,
            body: row.body,
            product_slug: row.product_slug,
            source_url: row.source_url,
            status: known(&row.status)?,
            owner_user_id: row.owner_user_id,
            notes_md: row.notes_md,
            created_at: row.created_at,
            events: Vec::new(),
        })
    }
}

impl TryFrom<EventRow> for AskEvent {
    type Error = StorageError;

    fn try_from(row: EventRow) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            kind: known(&row.kind)?,
            by_user_id: row.by_user_id,
            payload: row.payload.0,
            at: row.at,
        })
    }
}

#[async_trait]
impl AskRepository for PgAskRepository {
    async fn save(&self, ask: &Ask) -> Result<(), AskError> {
        let row = sqlx::query(
            "INSERT INTO asks (id, channel, name, email, body, product_slug, source_url, status,
                               owner_user_id, notes_md, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             ON CONFLICT (id) DO UPDATE SET status = $8, owner_user_id = $9, notes_md = $10",
        )
        .bind(ask.id)
        .bind(ask.channel.to_string())
        .bind(&ask.name)
        .bind(&ask.email)
        .bind(&ask.body)
        .bind(&ask.product_slug)
        .bind(&ask.source_url)
        .bind(ask.status.to_string())
        .bind(ask.owner_user_id)
        .bind(&ask.notes_md)
        .bind(ask.created_at);
        self.0.run(async |db| row.execute(db).await).await?;

        let mut events = QueryBuilder::<Postgres>::new(
            "INSERT INTO ask_events (id, ask_id, kind, by_user_id, payload, at) ",
        );
        events.push_values(&ask.events, |mut row, event| {
            row.push_bind(event.id)
                .push_bind(ask.id)
                .push_bind(event.kind.to_string())
                .push_bind(event.by_user_id)
                .push_bind(json_text(&event.payload))
                .push_unseparated("::json")
                .push_bind(event.at);
        });
        // Events never change once written.
        events.push(" ON CONFLICT (id) DO NOTHING");
        self.0
            .run(async |db| events.build().execute(db).await)
            .await?;
        Ok(())
    }

    async fn get(&self, id: Uuid) -> Result<Ask, AskError> {
        let ask = sqlx::query_as::<_, Row>("SELECT * FROM asks WHERE id = $1").bind(id);
        let events = sqlx::query_as::<_, EventRow>(
            "SELECT id, kind, by_user_id, payload, at FROM ask_events
             WHERE ask_id = $1 ORDER BY at, id",
        )
        .bind(id);
        let row = self.0.run(async |db| ask.fetch_optional(db).await).await?;
        let mut ask = Ask::try_from(row.ok_or(AskError::NotFound(id))?)?;
        let events = self.0.run(async |db| events.fetch_all(db).await).await?;
        ask.events = events
            .into_iter()
            .map(AskEvent::try_from)
            .collect::<Result<_, _>>()?;
        Ok(ask)
    }

    async fn list(&self, filter: AskFilter) -> Result<(Vec<Ask>, i64), AskError> {
        const MATCHES: &str = "
            FROM asks WHERE ($1::text IS NULL OR status = $1)
              AND ($2::text IS NULL OR channel = $2)
              AND ($3::text IS NULL OR name ILIKE $3 OR email ILIKE $3 OR body ILIKE $3)";
        let status = filter.status.map(|status| status.to_string());
        let channel = filter.channel.filter(|channel| !channel.is_empty());
        let needle = filter
            .query
            .filter(|query| !query.is_empty())
            .map(|query| format!("%{query}%"));
        let count = format!("SELECT count(*) {MATCHES}");
        let count = sqlx::query_scalar::<_, i64>(&count)
            .bind(&status)
            .bind(&channel)
            .bind(&needle);
        let page = format!("SELECT * {MATCHES} ORDER BY created_at DESC OFFSET $4 LIMIT $5");
        let page = sqlx::query_as::<_, Row>(&page)
            .bind(&status)
            .bind(&channel)
            .bind(&needle)
            .bind((filter.page - 1).saturating_mul(filter.page_size))
            .bind(filter.page_size);
        let total = self.0.run(async |db| count.fetch_one(db).await).await?;
        let rows = self.0.run(async |db| page.fetch_all(db).await).await?;
        let asks = rows
            .into_iter()
            .map(Ask::try_from)
            .collect::<Result<_, _>>()?;
        Ok((asks, total))
    }
}
