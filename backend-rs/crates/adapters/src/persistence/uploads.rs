use async_trait::async_trait;
use chrono::{DateTime, Utc};
use cyberdyne_domain::storage::StorageError;
use cyberdyne_domain::uploads::{StoredFile, UploadError, UploadRepository};
use sqlx::FromRow;
use uuid::Uuid;

use super::known;
use crate::database::UnitOfWork;

pub struct PgUploadRepository(pub UnitOfWork);

#[derive(FromRow)]
struct Row {
    id: Uuid,
    original_filename: String,
    stored_filename: String,
    category: String,
    content_type: String,
    size_bytes: i32,
    relative_path: String,
    url: String,
    uploaded_by: Option<Uuid>,
    created_at: DateTime<Utc>,
}

impl TryFrom<Row> for StoredFile {
    type Error = StorageError;

    fn try_from(row: Row) -> Result<Self, StorageError> {
        Ok(Self {
            id: row.id,
            original_filename: row.original_filename,
            stored_filename: row.stored_filename,
            category: known(&row.category)?,
            content_type: row.content_type,
            size_bytes: row.size_bytes,
            relative_path: row.relative_path,
            url: row.url,
            uploaded_by: row.uploaded_by,
            created_at: row.created_at,
        })
    }
}

#[async_trait]
impl UploadRepository for PgUploadRepository {
    async fn save(&self, file: &StoredFile) -> Result<(), StorageError> {
        let query = sqlx::query(
            "INSERT INTO uploads (id, original_filename, stored_filename, category, content_type,
                                  size_bytes, relative_path, url, uploaded_by, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(file.id)
        .bind(&file.original_filename)
        .bind(&file.stored_filename)
        .bind(file.category.as_str())
        .bind(&file.content_type)
        .bind(file.size_bytes)
        .bind(&file.relative_path)
        .bind(&file.url)
        .bind(file.uploaded_by)
        .bind(file.created_at);
        self.0.run(async |db| query.execute(db).await).await?;
        Ok(())
    }

    async fn get(&self, id: Uuid) -> Result<StoredFile, UploadError> {
        let query = sqlx::query_as::<_, Row>("SELECT * FROM uploads WHERE id = $1").bind(id);
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        let row = row.await?.ok_or(UploadError::NotFound)?;
        Ok(row.try_into()?)
    }
}
