use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::bookmarks::{Bookmark, BookmarkError, BookmarkRepository};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use uuid::Uuid;

use super::known;
use crate::database::UnitOfWork;

pub struct PgBookmarkRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    user_id: Uuid,
    #[sqlx(rename = "type")]
    kind: String,
    #[sqlx(rename = "ref")]
    reference: String,
    at: DateTime<Utc>,
}

impl TryFrom<Row> for Bookmark {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            user_id: row.user_id,
            kind: known(&row.kind)?,
            reference: row.reference,
            at: row.at,
        })
    }
}

impl PgBookmarkRepository {
    /// `sql` inserts a bookmark, or returns the one already there.
    async fn put(&self, sql: &str, bookmark: Bookmark) -> Result<Bookmark, BookmarkError> {
        let query = sqlx::query_as::<_, Row>(sql)
            .bind(bookmark.id)
            .bind(bookmark.user_id)
            .bind(bookmark.kind.to_string())
            .bind(&bookmark.reference)
            .bind(bookmark.at);
        let row = self.0.run(async |db| query.fetch_one(db).await).await?;
        Ok(row.try_into()?)
    }
}

fn bookmarks(rows: Vec<Row>) -> Result<Vec<Bookmark>, BookmarkError> {
    let bookmarks: Result<_, StorageError> = rows.into_iter().map(Bookmark::try_from).collect();
    Ok(bookmarks?)
}

#[async_trait]
impl BookmarkRepository for PgBookmarkRepository {
    async fn add_favorite(&self, favorite: Bookmark) -> Result<Bookmark, BookmarkError> {
        // The update changes nothing; without it, a conflict would return no row.
        let sql = "INSERT INTO favorites (id, user_id, type, ref, added_at)
                   VALUES ($1, $2, $3, $4, $5)
                   ON CONFLICT (user_id, type, ref) DO UPDATE SET ref = excluded.ref
                   RETURNING id, user_id, type, ref, added_at AS at";
        self.put(sql, favorite).await
    }

    async fn list_favorites(&self, user_id: Uuid) -> Result<Vec<Bookmark>, BookmarkError> {
        let query = sqlx::query_as(
            "SELECT id, user_id, type, ref, added_at AS at FROM favorites
             WHERE user_id = $1 ORDER BY added_at DESC",
        )
        .bind(user_id);
        bookmarks(self.0.run(async |db| query.fetch_all(db).await).await?)
    }

    async fn remove_favorite(&self, user_id: Uuid, id: Uuid) -> Result<(), BookmarkError> {
        let query = sqlx::query("DELETE FROM favorites WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id);
        let deleted = self.0.run(async |db| query.execute(db).await).await?;
        match deleted.rows_affected() {
            0 => Err(BookmarkError::FavoriteNotFound(id)),
            _ => Ok(()),
        }
    }

    async fn record_view(&self, view: Bookmark) -> Result<Bookmark, BookmarkError> {
        let sql = "INSERT INTO recent_views (id, user_id, type, ref, viewed_at)
                   VALUES ($1, $2, $3, $4, $5)
                   ON CONFLICT (user_id, type, ref) DO UPDATE SET viewed_at = excluded.viewed_at
                   RETURNING id, user_id, type, ref, viewed_at AS at";
        self.put(sql, view).await
    }

    async fn list_recent(&self, user_id: Uuid, limit: i64) -> Result<Vec<Bookmark>, BookmarkError> {
        let query = sqlx::query_as(
            "SELECT id, user_id, type, ref, viewed_at AS at FROM recent_views
             WHERE user_id = $1 ORDER BY viewed_at DESC LIMIT $2",
        )
        .bind(user_id)
        .bind(limit);
        bookmarks(self.0.run(async |db| query.fetch_all(db).await).await?)
    }
}
