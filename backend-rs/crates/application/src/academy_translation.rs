//! Translates what changed of a course since it was last translated.

mod prompts;
pub mod worker;

use cyberdyne_domain::academy_translation::markdown::{MAX_SEGMENT_CHARS, Masked, segments};
use cyberdyne_domain::academy_translation::{
    AcademyTranslations, CourseRef, Failure, Passage, PassageKind, Report, Translation,
    TranslationError,
};
use cyberdyne_domain::ai_chat::ChatMessage;
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmRequest, ProviderError};
use cyberdyne_domain::course_translations::LANGUAGES;
use cyberdyne_domain::text::is_python_space;
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Whether a text is a Markdown document, whose structure stays, or a short plain field, which
/// must not gain any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Markdown,
    Plain,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextError {
    /// The model lost code or mathematics. Better to try again than to store the rest.
    Dropped {
        placeholders: usize,
    },
    Provider(ProviderError),
}

/// The part of the catalogue to work on. A slug wins over a limit.
pub fn select_courses(
    mut courses: Vec<CourseRef>,
    slug: Option<&str>,
    limit: Option<i64>,
) -> Vec<CourseRef> {
    if let Some(slug) = slug {
        courses.retain(|course| course.slug == slug);
    } else if let Some(limit) = limit {
        courses.truncate(usize::try_from(limit).unwrap_or(0));
    }
    courses
}

/// Stores the translations into all `languages` together, once the model has made them.
///
/// A passage the model garbled is reported and left out; any other failure stores nothing.
pub async fn translate_course(
    academy: &dyn AcademyTranslations,
    model: &dyn ChatModel,
    course: Uuid,
    languages: &[&str],
) -> Result<Report, TranslationError> {
    let mut report = Report::default();
    let mut translations = Vec::new();
    for language in languages
        .iter()
        .filter(|language| **language != LANGUAGES[0])
    {
        for passage in academy.passages(course, language).await? {
            let source_hash = digest(&passage.source());
            if passage.translated_from.as_ref() == Some(&source_hash) {
                report.skipped += 1;
                continue;
            }
            match translate_passage(model, &passage, language, source_hash).await {
                Ok(translation) => translations.push(translation),
                Err(TextError::Provider(error)) => return Err(error.into()),
                Err(TextError::Dropped { placeholders }) => report.failures.push(Failure {
                    kind: passage.kind,
                    id: passage.id,
                    label: passage.label(),
                    error: format!(
                        "translation dropped {placeholders} protected span(s) for {language}"
                    ),
                }),
            }
        }
    }
    report.translated = translations.len();
    if !translations.is_empty() {
        academy.save(&translations).await?;
    }
    Ok(report)
}

pub fn digest(source: &str) -> String {
    hex::encode(Sha256::digest(source))
}

async fn translate_passage(
    model: &dyn ChatModel,
    passage: &Passage,
    language: &str,
    source_hash: String,
) -> Result<Translation, TextError> {
    let style = match passage.kind {
        PassageKind::Lesson => Style::Markdown,
        _ => Style::Plain,
    };
    let title = translate_text(model, &passage.title, language, Style::Plain).await?;
    let body = match &passage.body {
        Some(body) => Some(translate_text(model, body, language, style).await?),
        None => None,
    };
    Ok(Translation {
        kind: passage.kind,
        id: passage.id,
        language: language.to_owned(),
        title,
        body,
        source_hash,
    })
}

/// Code and mathematics come back exactly as they were.
pub async fn translate_text(
    model: &dyn ChatModel,
    text: &str,
    language: &str,
    style: Style,
) -> Result<String, TextError> {
    if text.chars().all(is_python_space) {
        return Ok(text.to_owned());
    }
    let masked = Masked::new(text);
    let placeholders = masked.placeholders();
    let prompt = prompts::system_prompt(style, language);
    if style == Style::Plain || masked.text.chars().count() <= MAX_SEGMENT_CHARS {
        let answer = ask(model, &prompt, &masked.text, &placeholders).await?;
        return Ok(masked.restore(&answer));
    }
    let mut answers = Vec::new();
    for segment in segments(&masked.text, MAX_SEGMENT_CHARS) {
        let mut expected = placeholders.clone();
        expected.retain(|placeholder| segment.contains(placeholder));
        answers.push(ask(model, &prompt, &segment, &expected).await?);
    }
    Ok(masked.restore(&answers.join("\n\n")))
}

async fn ask(
    model: &dyn ChatModel,
    system_prompt: &str,
    text: &str,
    expected: &[String],
) -> Result<String, TextError> {
    let message = ChatMessage::user(Uuid::new_v4(), text, Vec::new());
    let request = LlmRequest {
        system_prompt,
        messages: &[message],
        tools: &[],
    };
    let answer = model.complete(request).await.map_err(TextError::Provider)?;
    let dropped = expected
        .iter()
        .filter(|placeholder| !answer.content.contains(*placeholder))
        .count();
    if dropped > 0 {
        return Err(TextError::Dropped {
            placeholders: dropped,
        });
    }
    Ok(answer.content)
}
