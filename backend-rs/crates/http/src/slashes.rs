//! Paths sent with a trailing slash, which no route has.

use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};

use crate::ApiError;
use crate::contract::CONTRACT;
use crate::docs;

/// Answers what no route matches: a redirect when only the trailing slash is wrong.
pub async fn redirect_or_not_found(uri: Uri) -> Response {
    match without_slash(&uri) {
        Some(location) => (
            StatusCode::TEMPORARY_REDIRECT,
            [(header::LOCATION, location)],
        )
            .into_response(),
        None => ApiError::not_found("Not Found").into_response(),
    }
}

/// Relative, because behind a proxy the service does not know its public scheme.
fn without_slash(uri: &Uri) -> Option<String> {
    let path = uri.path().strip_suffix('/')?.trim_end_matches('/');
    let templates = CONTRACT.operations().map(|(_, template)| template);
    let exists = templates
        .chain(docs::PATHS)
        .any(|template| matches(template, path));
    let query = uri.query().map(|query| format!("?{query}"));
    exists.then(|| format!("{path}{}", query.unwrap_or_default()))
}

fn matches(template: &str, path: &str) -> bool {
    let (mut expected, mut sent) = (template.split('/'), path.split('/'));
    loop {
        match (expected.next(), sent.next()) {
            (None, None) => return true,
            (Some(name), Some(value)) if name.starts_with('{') && !value.is_empty() => {}
            (Some(name), Some(value)) if name == value => {}
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_paths_are_redirected() {
        let redirect = |uri: &str| without_slash(&uri.parse().unwrap());
        for (sent, location) in [
            ("/api/v1/concepts/", "/api/v1/concepts"),
            ("/api/v1/concepts//", "/api/v1/concepts"),
            ("/api/v1/concepts/?q=a%20b", "/api/v1/concepts?q=a%20b"),
            ("/api/v1/courses/dsp-basics/", "/api/v1/courses/dsp-basics"),
            ("/docs/", "/docs"),
        ] {
            assert_eq!(redirect(sent).as_deref(), Some(location));
        }
        for sent in ["/", "/nope/", "/api/v1/concepts", "//evil.example/", "//"] {
            assert_eq!(redirect(sent), None, "{sent}");
        }
    }
}
