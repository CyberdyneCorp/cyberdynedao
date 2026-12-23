//! Uploaded files. Handlers take the [`Request`] last, after their guards, and call these.
//!
//! Upload routes need `DefaultBodyLimit::disable()`: `max_bytes` bounds each file instead.

use axum::RequestExt;
use axum::extract::Request;
use axum::extract::multipart::{Field, Multipart, MultipartError};
use axum::http::{HeaderMap, StatusCode, header};
use serde_json::{Value, json};

use crate::ApiError;
use crate::contract::{FieldError, missing};

/// As Starlette: a plain field larger than this is not read.
const MAX_TEXT_BYTES: usize = 1024 * 1024;

#[derive(Debug)]
pub struct Upload {
    pub filename: String,
    /// As sent, with any parameters.
    pub content_type: Option<String>,
    pub data: Vec<u8>,
}

/// The largest file to accept, and what to say about a larger one.
#[derive(Debug, Clone, Copy)]
pub struct Cap {
    pub max_bytes: usize,
    pub detail: &'static str,
}

impl Cap {
    fn of(max_bytes: usize) -> Self {
        let detail = "file exceeds maximum upload size";
        Self { max_bytes, detail }
    }
}

/// The file sent as `name`; the last one when it is repeated.
pub async fn one(request: Request, name: &str, max_bytes: usize) -> Result<Upload, ApiError> {
    one_of_type(request, name, |_| Ok(Cap::of(max_bytes))).await
}

/// Like [`one`], for routes that accept some types only: `cap` gets the declared type of a file
/// before its content is read, and may refuse it.
pub async fn one_of_type(
    request: Request,
    name: &str,
    cap: impl Fn(Option<&str>) -> Result<Cap, ApiError>,
) -> Result<Upload, ApiError> {
    let mut parts = read(request, name, cap).await?;
    match parts.pop() {
        Some(Part::File(upload)) => Ok(upload),
        Some(Part::Text(text)) => Err(not_a_file(vec!["body".into(), name.into()], text)),
        None => Err(absent(name)),
    }
}

/// Every file sent as `name`, at least one.
pub async fn many(request: Request, name: &str, max_bytes: usize) -> Result<Vec<Upload>, ApiError> {
    let parts = read(request, name, |_| Ok(Cap::of(max_bytes))).await?;
    if parts.is_empty() {
        return Err(absent(name));
    }
    let file = |(index, part)| match part {
        Part::File(upload) => Ok(upload),
        Part::Text(text) => Err(not_a_file(
            vec!["body".into(), name.into(), Value::from(index)],
            text,
        )),
    };
    parts.into_iter().enumerate().map(file).collect()
}

enum Part {
    File(Upload),
    Text(String),
}

async fn read(
    request: Request,
    name: &str,
    cap: impl Fn(Option<&str>) -> Result<Cap, ApiError>,
) -> Result<Vec<Part>, ApiError> {
    if !is_multipart(request.headers()) {
        return Ok(Vec::new());
    }
    let mut form: Multipart = request
        .extract()
        .await
        .map_err(|_| bad_form("Missing boundary in multipart."))?;
    let mut parts = Vec::new();
    while let Some(field) = form.next_field().await.map_err(unreadable)? {
        match field.name() {
            Some(found) if found == name => parts.push(part(field, &cap).await?),
            Some(_) => {}
            None => {
                let detail = r#"The Content-Disposition header field "name" must be provided."#;
                return Err(bad_form(detail));
            }
        }
    }
    Ok(parts)
}

async fn part(
    mut field: Field<'_>,
    cap: impl Fn(Option<&str>) -> Result<Cap, ApiError>,
) -> Result<Part, ApiError> {
    let filename = field.file_name().map(str::to_owned);
    let content_type = field
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned());
    let cap = match filename {
        Some(_) => cap(content_type.as_deref())?,
        None => Cap::of(MAX_TEXT_BYTES),
    };
    let mut data = Vec::new();
    while let Some(chunk) = field.chunk().await.map_err(unreadable)? {
        if data.len() + chunk.len() > cap.max_bytes {
            return Err(ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, cap.detail));
        }
        data.extend_from_slice(&chunk);
    }
    Ok(match filename {
        Some(filename) => Part::File(Upload {
            filename,
            content_type,
            data,
        }),
        None => Part::Text(String::from_utf8_lossy(&data).into_owned()),
    })
}

fn is_multipart(headers: &HeaderMap) -> bool {
    let sent = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok());
    sent.is_some_and(|value| {
        value
            .to_ascii_lowercase()
            .starts_with("multipart/form-data")
    })
}

fn bad_form(detail: &str) -> ApiError {
    ApiError::new(StatusCode::BAD_REQUEST, detail)
}

fn unreadable(_: MultipartError) -> ApiError {
    bad_form("There was an error parsing the body")
}

fn absent(name: &str) -> ApiError {
    ApiError::unprocessable(json!([missing(
        vec!["body".into(), name.into()],
        &Value::Null
    )]))
}

fn not_a_file(loc: Vec<Value>, text: String) -> ApiError {
    let msg = "Value error, Expected UploadFile, received: <class 'str'>".to_owned();
    let ctx = Some(json!({ "error": {} }));
    let error = FieldError {
        kind: "value_error",
        loc,
        msg,
        input: text.into(),
        ctx,
    };
    ApiError::unprocessable(json!([error]))
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::response::IntoResponse;
    use http_body_util::BodyExt;

    use super::*;

    const FILE: &str = "Content-Disposition: form-data; name=\"file\"; filename=\"a.txt\"";

    fn form(parts: &[(&str, &str)]) -> Request {
        let mut body: String = parts
            .iter()
            .map(|(head, data)| format!("--b\r\n{head}\r\n\r\n{data}\r\n"))
            .collect();
        body.push_str("--b--\r\n");
        Request::post("/")
            .header("content-type", "multipart/form-data; boundary=b")
            .body(Body::from(body))
            .unwrap()
    }

    async fn refusal(error: ApiError) -> (u16, Value) {
        let response = error.into_response();
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn the_last_file_wins_and_keeps_its_declared_type() {
        let typed = format!("{FILE}\r\nContent-Type: text/plain; charset=utf-8");
        let upload = one(form(&[(FILE, "x"), (&typed, "yy")]), "file", 2)
            .await
            .unwrap();
        assert_eq!(
            (upload.filename.as_str(), upload.data.as_slice()),
            ("a.txt", &b"yy"[..])
        );
        assert_eq!(
            upload.content_type.as_deref(),
            Some("text/plain; charset=utf-8")
        );
    }

    #[tokio::test]
    async fn refusals_match_fastapi() {
        let text = "Content-Disposition: form-data; name=\"file\"";
        let (status, body) = refusal(one(form(&[(text, "x")]), "file", 9).await.unwrap_err()).await;
        assert_eq!(
            (status, &body["detail"][0]["type"]),
            (422, &json!("value_error"))
        );

        let (status, body) = refusal(many(form(&[]), "file", 9).await.unwrap_err()).await;
        assert_eq!(
            (status, &body["detail"][0]["loc"]),
            (422, &json!(["body", "file"]))
        );

        let (status, body) =
            refusal(one(form(&[(FILE, "xyz")]), "file", 2).await.unwrap_err()).await;
        assert_eq!(
            (status, body),
            (413, json!({ "detail": "file exceeds maximum upload size" }))
        );

        let unbounded = Request::post("/")
            .header("content-type", "multipart/form-data")
            .body(Body::empty())
            .unwrap();
        let (status, body) = refusal(one(unbounded, "file", 2).await.unwrap_err()).await;
        assert_eq!(
            (status, body),
            (400, json!({ "detail": "Missing boundary in multipart." }))
        );
    }
}
