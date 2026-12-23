//! Public marketing pages.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use cyberdyne_adapters::persistence::content::PgContentRepository;
use cyberdyne_domain::content::{
    AboutPage, ContactIntro, ContactMethod, ContentError, ContentRepository, Project,
    ResourceGroup, ServiceSection, ServicesIntro, TeamMember,
};
use serde::Serialize;

use crate::{ApiError, AppState};

type Answer<T> = Result<Json<T>, ApiError>;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/content/team", get(team))
        .route("/api/v1/content/cyberdyne", get(about))
        .route("/api/v1/content/projects", get(projects))
        .route("/api/v1/content/services", get(services))
        .route("/api/v1/content/contact", get(contact))
        .route("/api/v1/content/resources", get(resources))
}

#[derive(Serialize)]
struct ServicesPage {
    sections: Vec<ServiceSection>,
    #[serde(flatten)]
    intro: ServicesIntro,
}

#[derive(Serialize)]
struct ContactPage {
    methods: Vec<ContactMethod>,
    intro: ContactIntro,
}

impl From<ContentError> for ApiError {
    fn from(error: ContentError) -> Self {
        match error {
            ContentError::NotSeeded(_) => Self::not_found(error.to_string()),
            ContentError::Storage(error) => error.into(),
        }
    }
}

fn open(state: &AppState) -> PgContentRepository {
    PgContentRepository(state.unit_of_work())
}

async fn team(State(state): State<AppState>) -> Answer<Vec<TeamMember>> {
    Ok(Json(open(&state).team().await?))
}

async fn about(State(state): State<AppState>) -> Answer<AboutPage> {
    Ok(Json(open(&state).about_page().await?))
}

async fn projects(State(state): State<AppState>) -> Answer<Vec<Project>> {
    Ok(Json(open(&state).projects().await?))
}

async fn services(State(state): State<AppState>) -> Answer<ServicesPage> {
    let content = open(&state);
    Ok(Json(ServicesPage {
        sections: content.service_sections().await?,
        intro: content.services_intro().await?,
    }))
}

async fn contact(State(state): State<AppState>) -> Answer<ContactPage> {
    let content = open(&state);
    Ok(Json(ContactPage {
        methods: content.contact_methods().await?,
        intro: content.contact_intro().await?,
    }))
}

async fn resources(State(state): State<AppState>) -> Answer<Vec<ResourceGroup>> {
    Ok(Json(open(&state).resource_groups().await?))
}
