//! Files a learner attaches to a message, turned into text a model can read.

use async_trait::async_trait;
use uuid::Uuid;

use crate::storage::StorageError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentRef {
    /// The upload's id.
    pub id: Uuid,
    pub filename: String,
    pub content_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngestedAttachment {
    pub reference: AttachmentRef,
    /// Extracted text, or a description of an image.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFile {
    pub reference: AttachmentRef,
    pub is_image: bool,
    pub data: Vec<u8>,
}

/// Read access to files uploaded earlier.
#[async_trait]
pub trait UploadedFiles: Send + Sync {
    /// `None` when the upload or its file is gone.
    async fn read(&self, id: Uuid) -> Result<Option<StoredFile>, StorageError>;
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ExtractionError(pub String);

#[async_trait]
pub trait TextExtractor: Send + Sync {
    /// Empty for types that hold no readable text.
    async fn extract(&self, data: Vec<u8>, content_type: &str) -> Result<String, ExtractionError>;
}

#[async_trait]
pub trait DocumentRenderer: Send + Sync {
    async fn render_pdf(
        &self,
        markdown: String,
        title: Option<String>,
    ) -> Result<Vec<u8>, ExtractionError>;
}
