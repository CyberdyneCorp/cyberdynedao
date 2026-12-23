//! Text out of documents, and documents out of text.

mod extract;
mod fonts;
mod layout;
mod markdown;

use async_trait::async_trait;
use cyberdyne_domain::ai_chat::attachments::{DocumentRenderer, ExtractionError, TextExtractor};
use cyberdyne_domain::text::head;

/// Bounds what one attachment adds to a prompt.
const MAX_CHARS: usize = 20_000;

/// Reads and writes documents away from the threads that serve requests. A malformed file that
/// makes a parser panic only fails its own request.
pub struct Documents;

async fn compute<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ExtractionError> + Send + 'static,
) -> Result<T, ExtractionError> {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|error| Err(ExtractionError(error.to_string())))
}

#[async_trait]
impl TextExtractor for Documents {
    async fn extract(&self, data: Vec<u8>, content_type: &str) -> Result<String, ExtractionError> {
        let mime = content_type.split(';').next().unwrap_or_default();
        let mime = mime.trim().to_lowercase();
        compute(move || {
            let text = extract::text(&data, &mime).map_err(ExtractionError)?;
            Ok(head(&text, MAX_CHARS).to_owned())
        })
        .await
    }
}

#[async_trait]
impl DocumentRenderer for Documents {
    async fn render_pdf(
        &self,
        markdown: String,
        title: Option<String>,
    ) -> Result<Vec<u8>, ExtractionError> {
        compute(move || Ok(layout::render(&markdown, title.as_deref()))).await
    }
}

#[cfg(test)]
mod tests;
