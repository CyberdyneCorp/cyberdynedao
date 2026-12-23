//! The signing key that verifies these is served with the course certificates, which share it.

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::certificates::render;
use cyberdyne_adapters::persistence::learning::PgLearnerRepository;
use cyberdyne_application::learning as use_cases;
use cyberdyne_domain::learning::Certificate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::learners::Repositories;
use crate::auth::Editor;
use crate::input::Input;
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/learning/certificates/{certificate_id}/verify",
            get(verify),
        )
        .route(
            "/api/v1/learning/certificates/{certificate_id}/pdf",
            get(download),
        )
        .route(
            "/api/v1/admin/learning/paths/{slug}/certificate/issue/{user_id}",
            post(issue),
        )
}

#[derive(Deserialize)]
struct ById {
    certificate_id: Uuid,
}

#[derive(Deserialize)]
struct ByLearner {
    slug: String,
    user_id: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CertificateResponse {
    id: Uuid,
    user_id: Uuid,
    path_slug: String,
    #[serde(with = "wire::timestamp")]
    issued_at: DateTime<Utc>,
    verification_hash: String,
    signed_payload: String,
}

#[derive(Serialize)]
struct VerificationResponse {
    valid: bool,
    certificate: Option<CertificateResponse>,
}

impl From<Certificate> for CertificateResponse {
    fn from(certificate: Certificate) -> Self {
        Self {
            id: certificate.id,
            user_id: certificate.user_id,
            path_slug: certificate.path_slug,
            issued_at: certificate.issued_at,
            verification_hash: certificate.verification_hash,
            signed_payload: certificate.signed_payload,
        }
    }
}

async fn verify(
    State(state): State<AppState>,
    input: Input<ById>,
) -> Result<Json<VerificationResponse>, ApiError> {
    let learners = PgLearnerRepository(state.unit_of_work());
    let id = input.path.certificate_id;
    let checked = use_cases::verify_certificate(&learners, &*state.certificate_signer, id).await?;
    Ok(Json(VerificationResponse {
        valid: checked.is_valid,
        certificate: checked.certificate.map(CertificateResponse::from),
    }))
}

/// Whoever knows the id may download it, as they may verify it.
async fn download(State(state): State<AppState>, input: Input<ById>) -> Result<Response, ApiError> {
    let stored = Repositories::new(&state.unit_of_work());
    let id = input.path.certificate_id;
    let site = &state.settings.public_site_url;
    let document =
        use_cases::certificate_document(&stored.catalogue, &stored.learners, id, site).await?;
    let disposition = format!("attachment; filename=\"certificate-{id}.pdf\"");
    let headers = [
        (header::CONTENT_TYPE, "application/pdf"),
        (header::CONTENT_DISPOSITION, disposition.as_str()),
    ];
    Ok((headers, render(&document)).into_response())
}

async fn issue(
    State(state): State<AppState>,
    _: Editor,
    input: Input<ByLearner>,
) -> Result<(StatusCode, Json<CertificateResponse>), ApiError> {
    let ByLearner { slug, user_id } = input.path;
    let work = state.unit_of_work();
    let certificate = Repositories::new(&work)
        .learning()
        .issue_certificate(&*state.certificate_signer, user_id, &slug)
        .await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(certificate.into())))
}
