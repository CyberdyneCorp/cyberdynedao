//! Marketing pages of the public site. The content is seeded by migrations and only read here.
//!
//! These types are both the stored documents (snake_case) and what clients get (camelCase).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::storage::StorageError;

/// Declares a document read as snake_case and written as camelCase.
macro_rules! document {
    ($($name:ident { $($(#[$attribute:meta])* $field:ident: $type:ty),+ $(,)? })+) => {$(
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all(serialize = "camelCase"))]
        pub struct $name { $($(#[$attribute])* pub $field: $type),+ }
    )+};
}

document! {
    TeamMember {
        id: String,
        name: String,
        title: String,
        image_url: String,
        bio: String,
        tags: Vec<String>,
        palette: String,
    }

    Project {
        id: String,
        name: String,
        icon: String,
        description: String,
        features: Vec<String>,
        extra_features: Option<Vec<String>>,
        palette: String,
        status: String,
        full_width: bool,
    }

    TitledText { title: String, description: String }
    NamedText { name: String, description: String }

    ServiceSection {
        id: String,
        icon: String,
        title: String,
        intro: String,
        bullets: Vec<TitledText>,
        palette: String,
        full_width: bool,
    }

    ServicesIntro {
        hero_subtitle: String,
        workflow_steps: Vec<TitledText>,
        why_points: Vec<TitledText>,
        cta_headline: String,
        cta_body: String,
        cta_pills: Vec<String>,
    }

    ContactMethod {
        id: String,
        name: String,
        icon: String,
        description: String,
        action: String,
        link: String,
        brand_solid: String,
        brand_hover: String,
        brand_rgb: String,
        tagline: String,
    }

    ContactIntro { headline: String, body: String }

    ResourceLink {
        label: String,
        href: String,
        #[serde(default)]
        disabled: bool,
    }

    ResourceGroup { id: String, icon: String, title: String, links: Vec<ResourceLink> }

    Domain {
        id: String,
        name: String,
        icon: String,
        palette: String,
        tagline: String,
        projects: Vec<String>,
        status: String,
    }

    TokenomicsRow { allocation: String, percentage: String, vesting: String }
    EconomicsRow { label: String, value: String }
    RoadmapItem { icon: String, text: String }

    RoadmapPhase {
        id: String,
        title: String,
        subtitle: String,
        status: String,
        color: String,
        items: Vec<RoadmapItem>,
    }

    AboutPage {
        hero_tagline: String,
        intro_lead: String,
        intro_bullets: Vec<String>,
        domains: Vec<Domain>,
        beliefs: Vec<TitledText>,
        target_users: Vec<NamedText>,
        tokenomics_rows: Vec<TokenomicsRow>,
        token_utility_points: Vec<String>,
        example_economics: Vec<EconomicsRow>,
        roadmap_phases: Vec<RoadmapPhase>,
        closing_headline: String,
        closing_body: String,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("{0} not seeded")]
    NotSeeded(&'static str),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Lists are in display order.
#[async_trait]
pub trait ContentRepository: Send + Sync {
    async fn team(&self) -> Result<Vec<TeamMember>, ContentError>;
    async fn projects(&self) -> Result<Vec<Project>, ContentError>;
    async fn service_sections(&self) -> Result<Vec<ServiceSection>, ContentError>;
    async fn contact_methods(&self) -> Result<Vec<ContactMethod>, ContentError>;
    async fn resource_groups(&self) -> Result<Vec<ResourceGroup>, ContentError>;
    async fn about_page(&self) -> Result<AboutPage, ContentError>;
    async fn services_intro(&self) -> Result<ServicesIntro, ContentError>;
    async fn contact_intro(&self) -> Result<ContactIntro, ContentError>;
}
