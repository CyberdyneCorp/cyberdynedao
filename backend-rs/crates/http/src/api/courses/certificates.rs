use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::certificates::render;
use cyberdyne_adapters::persistence::courses::{
    PgCourseCertificateRepository, PgCourseProgressRepository, PgCourseRepository,
};
use cyberdyne_application::courses as use_cases;
use cyberdyne_domain::certificates::SignerUnavailable;
use cyberdyne_domain::courses::{CourseCertificate, CourseCertificateRepository, CourseError};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{BySlug, learning};
use crate::auth::{Person, Pro};
use crate::input::Input;
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/learning/certificates/signing-key",
            get(signing_key),
        )
        .route(
            "/api/v1/courses/certificates/{certificate_id}/verify",
            get(verify),
        )
        .route(
            "/api/v1/courses/certificates/{certificate_id}/pdf",
            get(download),
        )
        .route("/api/v1/courses/{slug}/certificate", get(read).post(claim))
}

#[derive(Deserialize)]
struct ById {
    certificate_id: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CertificateResponse {
    id: Uuid,
    user_id: Uuid,
    course_slug: String,
    #[serde(with = "wire::timestamp")]
    issued_at: DateTime<Utc>,
    verification_hash: String,
}

#[derive(Serialize)]
struct VerificationResponse {
    valid: bool,
    certificate: Option<CertificateResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SigningKeyResponse {
    algorithm: &'static str,
    public_key: Option<String>,
}

impl From<CourseCertificate> for CertificateResponse {
    fn from(certificate: CourseCertificate) -> Self {
        Self {
            id: certificate.id,
            user_id: certificate.user_id,
            course_slug: certificate.course_slug,
            issued_at: certificate.issued_at,
            verification_hash: certificate.verification_hash,
        }
    }
}

impl From<SignerUnavailable> for ApiError {
    fn from(error: SignerUnavailable) -> Self {
        Self::Internal(error.to_string())
    }
}

/// Lets others verify certificates by themselves, when the scheme allows it.
async fn signing_key(
    State(state): State<AppState>,
    _: Input,
) -> Result<Json<SigningKeyResponse>, ApiError> {
    let key = state.certificate_signer.verification_key()?;
    Ok(Json(SigningKeyResponse {
        algorithm: key.algorithm,
        public_key: key.public_key,
    }))
}

async fn verify(
    State(state): State<AppState>,
    input: Input<ById>,
) -> Result<Json<VerificationResponse>, ApiError> {
    let certificates = PgCourseCertificateRepository(state.unit_of_work());
    let id = input.path.certificate_id;
    let checked =
        use_cases::verify_certificate(&certificates, &*state.certificate_signer, id).await?;
    Ok(Json(VerificationResponse {
        valid: checked.is_valid,
        certificate: checked.certificate.map(CertificateResponse::from),
    }))
}

/// Whoever knows the id may download it, as they may verify it.
async fn download(State(state): State<AppState>, input: Input<ById>) -> Result<Response, ApiError> {
    let work = state.unit_of_work();
    let certificates = PgCourseCertificateRepository(work.clone());
    let courses = PgCourseRepository(work);
    let id = input.path.certificate_id;
    let site = &state.settings.public_site_url;
    let document = use_cases::certificate_document(&certificates, &courses, id, site).await?;
    let disposition = format!("attachment; filename=\"certificate-{id}.pdf\"");
    let headers = [
        (header::CONTENT_TYPE, "application/pdf"),
        (header::CONTENT_DISPOSITION, disposition.as_str()),
    ];
    Ok((headers, render(&document)).into_response())
}

async fn claim(
    State(state): State<AppState>,
    Pro(user): Pro,
    input: Input<BySlug>,
) -> Result<(StatusCode, Json<CertificateResponse>), ApiError> {
    let work = state.unit_of_work();
    let progress = PgCourseProgressRepository(work.clone());
    let certificates = PgCourseCertificateRepository(work.clone());
    let certificate = learning(&state, &progress, &certificates)
        .claim_certificate(user.user_id, &input.path.slug)
        .await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(certificate.into())))
}

async fn read(
    State(state): State<AppState>,
    Person(user): Person,
    input: Input<BySlug>,
) -> Result<Json<CertificateResponse>, ApiError> {
    let certificates = PgCourseCertificateRepository(state.unit_of_work());
    let issued = certificates.of_learner(user.user_id, &input.path.slug);
    let issued = issued.await?.ok_or(CourseError::CertificateNotFound)?;
    Ok(Json(issued.into()))
}
