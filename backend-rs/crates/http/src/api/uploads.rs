//! Files sent by editors, and by learners for the tutor to read.

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::persistence::uploads::PgUploadRepository;
use cyberdyne_application::uploads as use_cases;
use cyberdyne_domain::uploads::{
    IncomingFile, MAX_UPLOAD_BYTES, StoredFile, UploadError, UploadRepository,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{Editor, Person};
use crate::input::Input;
use crate::multipart::{self, Upload};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/admin/uploads", post(upload_as_editor))
        .route("/api/v1/admin/uploads/batch", post(upload_batch))
        .route("/api/v1/uploads", post(upload_as_learner))
        .layer(DefaultBodyLimit::disable())
        .route("/api/v1/uploads/{upload_id}", get(read))
}

#[derive(Deserialize)]
struct ById {
    upload_id: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UploadResponse {
    id: Uuid,
    original_filename: String,
    stored_filename: String,
    category: &'static str,
    content_type: String,
    size_bytes: i32,
    url: String,
    uploaded_by: Option<Uuid>,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
    status: &'static str,
}

#[derive(Serialize)]
struct ListResponse {
    items: Vec<UploadResponse>,
}

impl From<StoredFile> for UploadResponse {
    fn from(file: StoredFile) -> Self {
        Self {
            id: file.id,
            original_filename: file.original_filename,
            stored_filename: file.stored_filename,
            category: file.category.as_str(),
            content_type: file.content_type,
            size_bytes: file.size_bytes,
            url: file.url,
            uploaded_by: file.uploaded_by,
            created_at: file.created_at,
            status: "stored",
        }
    }
}

impl From<UploadError> for ApiError {
    fn from(error: UploadError) -> Self {
        let detail = error.to_string();
        match error {
            UploadError::UnsupportedMediaType(_) => {
                Self::new(StatusCode::UNSUPPORTED_MEDIA_TYPE, detail)
            }
            UploadError::TooLarge { .. } => Self::new(StatusCode::PAYLOAD_TOO_LARGE, detail),
            UploadError::UnsafeFilename(_) => Self::unprocessable(detail),
            UploadError::NotFound => Self::not_found(detail),
            UploadError::Storage(error) => error.into(),
        }
    }
}

fn incoming(upload: Upload) -> IncomingFile {
    let or = |text: Option<String>, default: &str| {
        text.filter(|text| !text.is_empty())
            .unwrap_or_else(|| default.to_owned())
    };
    IncomingFile {
        filename: or(Some(upload.filename), "upload"),
        content_type: or(upload.content_type, "application/octet-stream"),
        data: upload.data,
    }
}

async fn store(
    state: &AppState,
    uploaded_by: Uuid,
    files: Vec<Upload>,
) -> Result<Vec<UploadResponse>, ApiError> {
    let work = state.unit_of_work();
    let uploads = PgUploadRepository(work.clone());
    let prefix = &state.settings.media_url_prefix;
    let files = files.into_iter().map(incoming).collect();
    let stored = use_cases::save(&uploads, &*state.storage, prefix, uploaded_by, files).await?;
    work.commit().await?;
    Ok(stored.into_iter().map(UploadResponse::from).collect())
}

async fn upload(
    state: &AppState,
    uploaded_by: Uuid,
    request: Request,
) -> Result<(StatusCode, Json<UploadResponse>), ApiError> {
    let file = multipart::one(request, "file", MAX_UPLOAD_BYTES).await?;
    let mut stored = store(state, uploaded_by, vec![file]).await?;
    let stored = stored
        .pop()
        .ok_or_else(|| ApiError::Internal("nothing was stored".to_owned()))?;
    Ok((StatusCode::CREATED, Json(stored)))
}

async fn upload_as_editor(
    State(state): State<AppState>,
    Editor(user): Editor,
    request: Request,
) -> Result<(StatusCode, Json<UploadResponse>), ApiError> {
    upload(&state, user.user_id, request).await
}

async fn upload_as_learner(
    State(state): State<AppState>,
    Person(user): Person,
    request: Request,
) -> Result<(StatusCode, Json<UploadResponse>), ApiError> {
    upload(&state, user.user_id, request).await
}

async fn upload_batch(
    State(state): State<AppState>,
    Editor(user): Editor,
    request: Request,
) -> Result<(StatusCode, Json<ListResponse>), ApiError> {
    let files = multipart::many(request, "files", MAX_UPLOAD_BYTES).await?;
    let items = store(&state, user.user_id, files).await?;
    Ok((StatusCode::CREATED, Json(ListResponse { items })))
}

async fn read(
    State(state): State<AppState>,
    input: Input<ById>,
) -> Result<Json<UploadResponse>, ApiError> {
    let uploads = PgUploadRepository(state.unit_of_work());
    Ok(Json(uploads.get(input.path.upload_id).await?.into()))
}
