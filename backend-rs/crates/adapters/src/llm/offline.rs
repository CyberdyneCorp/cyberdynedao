//! Stand-ins used without an API key, so that every feature still answers in development.

use std::collections::BTreeSet;

use async_trait::async_trait;
use cyberdyne_domain::ai_chat::llm::{
    ChatModel, EmbeddingModel, LlmChunk, LlmRequest, LlmResponse, ProviderError, VisionModel,
};
use futures_core::stream::BoxStream;
use futures_util::{StreamExt, stream};
use sha1::{Digest, Sha1};

const REPLY: &str = "I'm running in offline mode — set OPENAI_API_KEY to enable the live model.";
const UNAVAILABLE: &str = "image description unavailable (vision model not configured)";
const DIMENSIONS: usize = 256;
/// Words without a topic, which would dilute the overlap of short texts.
const STOPWORDS: [&str; 24] = [
    "a", "an", "and", "are", "as", "at", "be", "by", "do", "for", "from", "how", "i", "in", "is",
    "it", "of", "on", "or", "the", "to", "what", "which", "with",
];

pub struct OfflineChat;

impl OfflineChat {
    fn answer() -> LlmResponse {
        LlmResponse {
            content: REPLY.to_owned(),
            model: "mock-offline".to_owned(),
            ..LlmResponse::default()
        }
    }
}

#[async_trait]
impl ChatModel for OfflineChat {
    async fn complete(&self, _: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        Ok(Self::answer())
    }

    /// Word by word, as a live model would.
    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        let words = REPLY.split(' ').enumerate().map(|(index, word)| {
            LlmChunk::Delta(match index {
                0 => word.to_owned(),
                _ => format!(" {word}"),
            })
        });
        let answer = std::iter::once_with(|| LlmChunk::Complete(Self::answer()));
        stream::iter(words.chain(answer).map(Ok)).boxed()
    }
}

pub struct OfflineVision;

#[async_trait]
impl VisionModel for OfflineVision {
    async fn describe_image(&self, _: &[u8], _: &str, _: &str) -> Result<String, ProviderError> {
        Ok(UNAVAILABLE.to_owned())
    }
}

/// Texts are similar when they share words: each distinct word sets one of a few dimensions.
pub struct OfflineEmbeddings;

impl OfflineEmbeddings {
    fn vector(text: &str) -> Vec<f64> {
        let mut vector = vec![0.0; DIMENSIONS];
        let text = text.to_lowercase();
        let words: BTreeSet<&str> = text
            .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
            .filter(|word| word.len() > 1 && !STOPWORDS.contains(word))
            .collect();
        for word in words {
            let digest = Sha1::digest(word);
            let hash = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
            vector[hash as usize % DIMENSIONS] = 1.0;
        }
        let norm = vector.iter().sum::<f64>().sqrt();
        if norm > 0.0 {
            vector.iter_mut().for_each(|value| *value /= norm);
        }
        vector
    }
}

#[async_trait]
impl EmbeddingModel for OfflineEmbeddings {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f64>>, ProviderError> {
        Ok(texts.iter().map(|text| Self::vector(text)).collect())
    }
}
