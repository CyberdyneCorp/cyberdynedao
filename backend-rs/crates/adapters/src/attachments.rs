//! Files uploaded earlier, as attachments of a chat message.

use std::sync::Arc;

use async_trait::async_trait;
use cyberdyne_domain::ai_chat::attachments::{AttachmentRef, StoredFile, UploadedFiles};
use cyberdyne_domain::storage::StorageError;
use cyberdyne_domain::uploads::{FileStorage, UploadCategory, UploadError, UploadRepository};
use sqlx::PgPool;
use uuid::Uuid;

use crate::database::UnitOfWork;
use crate::persistence::uploads::PgUploadRepository;

pub struct StoredUploads {
    pub pool: PgPool,
    pub storage: Arc<dyn FileStorage>,
}

impl StoredUploads {
    async fn load(&self, id: Uuid) -> Result<StoredFile, UploadError> {
        // The row's connection is released before the file, which may be large, is read.
        let upload = {
            let work = UnitOfWork::new(self.pool.clone());
            PgUploadRepository(work).get(id).await?
        };
        let data = self.storage.read(&upload.relative_path).await?;
        Ok(StoredFile {
            reference: AttachmentRef {
                id,
                filename: upload.original_filename,
                content_type: upload.content_type,
            },
            is_image: upload.category == UploadCategory::Image,
            data,
        })
    }
}

#[async_trait]
impl UploadedFiles for StoredUploads {
    async fn read(&self, id: Uuid) -> Result<Option<StoredFile>, StorageError> {
        match self.load(id).await {
            Ok(file) => Ok(Some(file)),
            Err(UploadError::NotFound) => Ok(None),
            Err(error) => Err(StorageError::new(error)),
        }
    }
}
