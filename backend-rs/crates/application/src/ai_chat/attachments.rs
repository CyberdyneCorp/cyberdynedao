//! Turns uploaded files into text for the prompt.

use std::sync::Arc;

use cyberdyne_domain::ai_chat::ChatError;
use cyberdyne_domain::ai_chat::attachments::{IngestedAttachment, TextExtractor, UploadedFiles};
use cyberdyne_domain::ai_chat::llm::VisionModel;
use uuid::Uuid;

const IMAGE_PROMPT: &str = "Describe this image and transcribe any text in it (OCR) so it can be \
used to answer a question about it. Be concise and factual.";

#[derive(Clone)]
pub struct Ingestor {
    pub files: Arc<dyn UploadedFiles>,
    pub extractor: Arc<dyn TextExtractor>,
    pub vision: Arc<dyn VisionModel>,
}

impl Ingestor {
    /// Uploads that no longer exist are skipped: a stale reference must not fail the turn.
    pub async fn ingest(&self, uploads: &[Uuid]) -> Result<Vec<IngestedAttachment>, ChatError> {
        let mut ingested = Vec::new();
        for id in uploads {
            let Some(file) = self.files.read(*id).await? else {
                continue;
            };
            let content_type = &file.reference.content_type;
            let text = if file.is_image {
                self.vision
                    .describe_image(&file.data, content_type, IMAGE_PROMPT)
                    .await?
            } else {
                self.extractor.extract(file.data, content_type).await?
            };
            ingested.push(IngestedAttachment {
                reference: file.reference,
                text,
            });
        }
        Ok(ingested)
    }
}
