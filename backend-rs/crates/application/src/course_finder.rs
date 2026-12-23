//! Scan to learn: from a photographed question to the courses that cover it.

use std::sync::{Arc, LazyLock};

use cyberdyne_domain::ai_chat::llm::{EmbeddingModel, ProviderError, VisionModel};
use cyberdyne_domain::course_finder::{
    CatalogEntry, CatalogTexts, CourseMatch, FinderError, RELEVANCE_THRESHOLD, ScanQuery,
    rank_matches,
};
use regex::Regex;
use serde_json::{Map, Value};
use tokio::sync::OnceCell;

pub const TOP_MATCHES: usize = 5;

type EmbeddedEntry = (CatalogEntry, Vec<f64>);

/// The catalog's embedded texts. One instance serves the process, so that the catalog is
/// embedded once, on first use. A failed build is tried again by the next search.
pub struct CatalogIndex {
    texts: Arc<dyn CatalogTexts>,
    embedder: Arc<dyn EmbeddingModel>,
    entries: OnceCell<Arc<Vec<EmbeddedEntry>>>,
}

impl CatalogIndex {
    pub fn new(texts: Arc<dyn CatalogTexts>, embedder: Arc<dyn EmbeddingModel>) -> Self {
        Self {
            texts,
            embedder,
            entries: OnceCell::new(),
        }
    }

    async fn build(&self) -> Result<Arc<Vec<EmbeddedEntry>>, FinderError> {
        let entries = self.texts.entries().await?;
        if entries.is_empty() {
            return Ok(Arc::default());
        }
        let texts: Vec<String> = entries.iter().map(|entry| entry.text.clone()).collect();
        let vectors = self.embedder.embed(&texts).await?;
        if vectors.len() != entries.len() {
            let problem = format!("{} vectors for {} texts", vectors.len(), entries.len());
            return Err(ProviderError::Unreadable(problem).into());
        }
        Ok(Arc::new(entries.into_iter().zip(vectors).collect()))
    }

    pub async fn search(&self, query: &str) -> Result<Vec<CourseMatch>, FinderError> {
        let entries = self.entries.get_or_try_init(|| self.build()).await?;
        if entries.is_empty() || query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let vectors = self.embedder.embed(&[query.to_owned()]).await?;
        let vector = vectors
            .into_iter()
            .next()
            .ok_or_else(|| ProviderError::Unreadable("the query was not embedded".to_owned()))?;
        let entries = entries.clone();
        // Comparing with a whole catalog takes milliseconds of computing.
        let ranking = tokio::task::spawn_blocking(move || {
            rank_matches(&vector, &entries, TOP_MATCHES, RELEVANCE_THRESHOLD)
        });
        Ok(ranking
            .await
            .map_err(|error| ProviderError::Unreadable(error.to_string()))?)
    }
}

pub struct ScanResult {
    pub query: ScanQuery,
    /// Best first; empty when no course covers the question.
    pub matches: Vec<CourseMatch>,
}

/// The image is only analyzed, never kept.
pub async fn scan(
    vision: &dyn VisionModel,
    index: &CatalogIndex,
    image: &[u8],
    content_type: &str,
) -> Result<ScanResult, FinderError> {
    let query = read_question(vision, image, content_type).await?;
    let mut parts = vec![query.question.as_str()];
    parts.extend(query.subject.as_deref());
    parts.extend(query.keywords.iter().map(String::as_str));
    parts.retain(|part| !part.is_empty());
    let matches = index.search(parts.join(" ").trim()).await?;
    Ok(ScanResult { query, matches })
}

const QUESTION_PROMPT: &str = "You are reading a photo of a study question (homework, exam, textbook). \
Extract the core question and classify it. Respond with STRICT JSON only, \
no prose, no code fences, in exactly this shape: \
{\"question\": \"<the question text>\", \"subject\": \"<academic subject or null>\", \
\"keywords\": [\"<key topic>\", ...]}. \
Keep keywords to the 3-6 most salient topical terms.";

pub async fn read_question(
    vision: &dyn VisionModel,
    image: &[u8],
    content_type: &str,
) -> Result<ScanQuery, ProviderError> {
    let answer = vision
        .describe_image(image, content_type, QUESTION_PROMPT)
        .await?;
    Ok(parse_question(&answer))
}

/// Models do not always obey: without usable JSON, the whole answer is the question.
fn parse_question(answer: &str) -> ScanQuery {
    let text = answer.trim();
    let Some(fields) = json_object(text) else {
        return ScanQuery {
            question: text.to_owned(),
            ..ScanQuery::default()
        };
    };
    let keywords = fields.get("keywords").and_then(Value::as_array);
    ScanQuery {
        question: filled(fields.get("question")).unwrap_or_else(|| text.to_owned()),
        subject: filled(fields.get("subject")),
        keywords: keywords
            .into_iter()
            .flatten()
            .filter_map(|keyword| filled(Some(keyword)))
            .collect(),
    }
}

fn filled(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Tolerates code fences and prose around the object.
fn json_object(text: &str) -> Option<Map<String, Value>> {
    #[allow(clippy::unwrap_used, reason = "the pattern is a constant")]
    static FENCE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^```(?:json)?\s*|\s*```$").unwrap());
    let unfenced = FENCE.replace_all(text, "");
    let candidate = unfenced.trim();
    let braces = candidate
        .find('{')
        .zip(candidate.rfind('}'))
        .filter(|(start, end)| start < end)
        .map_or("", |(start, end)| &candidate[start..=end]);
    [candidate, braces]
        .into_iter()
        .find_map(|attempt| serde_json::from_str(attempt).ok())
}
