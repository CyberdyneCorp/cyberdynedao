//! Content language of a request: `?lang=`, then `Accept-Language`, then English.

use axum::extract::{FromRequestParts, Query};
use axum::http::header;
use axum::http::request::Parts;
use serde::Deserialize;

use crate::ApiError;

const DEFAULT_LANGUAGE: &str = "en";
/// Later entries win a primary-subtag tie, though today no two share one.
const SUPPORTED_LANGUAGES: [&str; 4] = ["en", "pt-BR", "es", "fr"];

pub struct Locale(pub &'static str);

#[derive(Deserialize)]
struct LangQuery {
    lang: Option<String>,
}

impl<S: Send + Sync> FromRequestParts<S> for Locale {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, ApiError> {
        let lang = Query::<LangQuery>::try_from_uri(&parts.uri)
            .ok()
            .and_then(|q| q.0.lang);
        let header = parts
            .headers
            .get(header::ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok());
        Ok(Self(resolve(lang.as_deref(), header)))
    }
}

fn resolve(lang: Option<&str>, accept_language: Option<&str>) -> &'static str {
    lang.and_then(match_language)
        .or_else(|| accept_language.and_then(from_accept_language))
        .unwrap_or(DEFAULT_LANGUAGE)
}

/// An exact tag wins; otherwise the primary subtag decides, so `pt-PT` gives `pt-BR`.
pub fn match_language(tag: &str) -> Option<&'static str> {
    let tag = tag.trim().to_lowercase();
    let primary = |tag: &str| tag.split('-').next().unwrap_or_default().to_lowercase();
    let find = |matches: &dyn Fn(&str) -> bool| {
        SUPPORTED_LANGUAGES
            .into_iter()
            .find(|language| matches(language))
    };
    find(&|language| language.to_lowercase() == tag)
        .or_else(|| find(&|language| primary(language) == primary(&tag)))
}

fn from_accept_language(header: &str) -> Option<&'static str> {
    let mut tags: Vec<(f64, &str)> = header
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (tag, parameters) = part.split_once(';').unwrap_or((part, ""));
            let quality = parameters
                .strip_prefix("q=")
                .map_or(1.0, |q| q.trim().parse().unwrap_or(0.0));
            (quality, tag.trim())
        })
        .collect();
    tags.sort_by(|a, b| b.0.total_cmp(&a.0));
    tags.into_iter().find_map(|(_, tag)| match_language(tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_languages() {
        for (tag, expected) in [
            ("pt-BR", Some("pt-BR")),
            ("PT-br", Some("pt-BR")),
            ("pt-PT", Some("pt-BR")),
            ("es", Some("es")),
            ("fr-CA", Some("fr")),
            ("en-US", Some("en")),
            ("de", None),
            ("", None),
        ] {
            assert_eq!(match_language(tag), expected, "{tag}");
        }
    }

    #[test]
    fn query_parameter_wins_over_header() {
        assert_eq!(resolve(Some("es"), Some("fr")), "es");
    }

    #[test]
    fn falls_back_to_the_header() {
        assert_eq!(resolve(None, Some("pt-BR,pt;q=0.9,en;q=0.8")), "pt-BR");
    }

    #[test]
    fn honours_quality_order() {
        assert_eq!(resolve(None, Some("fr;q=0.4, en;q=0.9")), "en");
    }

    #[test]
    fn defaults_to_english() {
        assert_eq!(resolve(None, Some("de-DE,de;q=0.9")), "en");
        assert_eq!(resolve(None, None), "en");
    }

    #[test]
    fn unsupported_query_falls_through_to_header() {
        assert_eq!(resolve(Some("klingon"), Some("es")), "es");
    }
}
