use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use cyberdyne_adapters::persistence::learning::PgCatalogueRepository;
use cyberdyne_application::learning as use_cases;
use cyberdyne_domain::learning::{CatalogueRepository, EntryKind, EntryTranslation};
use serde::{Deserialize, Serialize};

use super::BySlug;
use crate::auth::Editor;
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState};

pub fn routes() -> Router<AppState> {
    routes_of(EntryKind::Module, "/api/v1/admin/learning/modules")
        .merge(routes_of(EntryKind::Path, "/api/v1/admin/learning/paths"))
}

fn routes_of(kind: EntryKind, entries: &str) -> Router<AppState> {
    let list = move |State(state): State<AppState>, _: Editor, input: Input<BySlug>| {
        list(state, kind, input.path.slug)
    };
    let save =
        move |State(state): State<AppState>,
              _: Editor,
              input: Input<ByLanguage, Nothing, SaveRequest>| { save(state, kind, input) };
    let remove = move |State(state): State<AppState>, _: Editor, input: Input<ByLanguage>| {
        remove(state, kind, input.path)
    };
    Router::new()
        .route(&format!("{entries}/{{slug}}/translations"), get(list))
        .route(
            &format!("{entries}/{{slug}}/translations/{{language}}"),
            put(save).delete(remove),
        )
}

#[derive(Deserialize)]
struct ByLanguage {
    slug: String,
    language: String,
}

#[derive(Deserialize)]
struct SaveRequest {
    title: String,
    #[serde(default)]
    description: String,
}

#[derive(Serialize)]
struct TranslationResponse {
    language: String,
    title: String,
    description: String,
}

impl From<EntryTranslation> for TranslationResponse {
    fn from(translation: EntryTranslation) -> Self {
        Self {
            language: translation.language,
            title: translation.title,
            description: translation.description,
        }
    }
}

async fn list(
    state: AppState,
    kind: EntryKind,
    slug: String,
) -> Result<Json<Vec<TranslationResponse>>, ApiError> {
    let catalogue = PgCatalogueRepository(state.unit_of_work());
    let translations = catalogue.translations(kind, &slug).await?;
    Ok(Json(translations.into_iter().map(Into::into).collect()))
}

async fn save(
    state: AppState,
    kind: EntryKind,
    input: Input<ByLanguage, Nothing, SaveRequest>,
) -> Result<Json<TranslationResponse>, ApiError> {
    let translation = EntryTranslation {
        language: input.path.language,
        title: input.body.title,
        description: input.body.description,
    };
    let work = state.unit_of_work();
    let catalogue = PgCatalogueRepository(work.clone());
    use_cases::save_translation(&catalogue, kind, &input.path.slug, &translation).await?;
    work.commit().await?;
    Ok(Json(translation.into()))
}

async fn remove(
    state: AppState,
    kind: EntryKind,
    translation: ByLanguage,
) -> Result<StatusCode, ApiError> {
    let ByLanguage { slug, language } = translation;
    let work = state.unit_of_work();
    let catalogue = PgCatalogueRepository(work.clone());
    use_cases::delete_translation(&catalogue, kind, &slug, &language).await?;
    work.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
