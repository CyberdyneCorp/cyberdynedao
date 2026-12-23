//! Public reading and syndication of the blog, and editor authoring.

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::blog::PgBlogRepository;
use cyberdyne_application::blog as use_cases;
use cyberdyne_domain::blog::{BlogError, BlogRepository, Post, PostDraft, PostFilter, PostStatus};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::{EDITOR_SCOPE, Editor, OptionalUser};
use crate::input::{Input, Nothing};
use crate::{ApiError, AppState, wire};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/blog/posts", get(list))
        .route("/api/v1/blog/posts/{slug}", get(read))
        .route("/api/v1/blog/rss.xml", get(feed))
        .route("/api/v1/admin/blog/posts", post(create))
        .route("/api/v1/admin/blog/posts/{slug}/publish", post(publish))
}

#[derive(Deserialize)]
struct BySlug {
    slug: String,
}

#[derive(Deserialize)]
struct Browse {
    category: Option<String>,
    tag: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateRequest {
    title: String,
    body_md: String,
    #[serde(default)]
    excerpt: String,
    slug: Option<String>,
    category_slug: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    id: Uuid,
    slug: String,
    title: String,
    excerpt: String,
    category_slug: Option<String>,
    tags: Vec<String>,
    status: PostStatus,
    #[serde(with = "wire::timestamp")]
    created_at: DateTime<Utc>,
    #[serde(with = "wire::optional_timestamp")]
    published_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Detail {
    #[serde(flatten)]
    summary: Summary,
    body_md: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ListResponse {
    items: Vec<Summary>,
    total: i64,
    page: i64,
    page_size: i64,
}

impl From<Post> for Summary {
    fn from(post: Post) -> Self {
        Self {
            id: post.id,
            slug: post.slug,
            title: post.title,
            excerpt: post.excerpt,
            category_slug: post.category_slug,
            tags: post.tags,
            status: post.status,
            created_at: post.created_at,
            published_at: post.published_at,
        }
    }
}

impl From<Post> for Detail {
    fn from(mut post: Post) -> Self {
        Self {
            body_md: std::mem::take(&mut post.body_md),
            summary: post.into(),
        }
    }
}

impl From<BlogError> for ApiError {
    fn from(error: BlogError) -> Self {
        let detail = error.to_string();
        match error {
            BlogError::NotFound => Self::not_found(detail),
            BlogError::DuplicateSlug(_) | BlogError::AlreadyPublished(_) => Self::conflict(detail),
            // Blank text that passes the contract has always been answered with a 500.
            BlogError::Invalid(_) => Self::Internal(detail),
            BlogError::Storage(error) => error.into(),
        }
    }
}

fn open(state: &AppState) -> (UnitOfWork, PgBlogRepository) {
    let work = state.unit_of_work();
    (work.clone(), PgBlogRepository(work))
}

/// Only the scope counts here: admins without it read the blog like everyone else.
fn sees_drafts(caller: &OptionalUser) -> bool {
    let user = caller.0.as_ref();
    user.is_some_and(|user| user.scopes.contains(EDITOR_SCOPE))
}

async fn list(
    State(state): State<AppState>,
    caller: OptionalUser,
    input: Input<Nothing, Browse>,
) -> Result<Json<ListResponse>, ApiError> {
    let (page, page_size) = (
        input.query.page.unwrap_or(1),
        input.query.page_size.unwrap_or(20),
    );
    let filter = PostFilter {
        category: input.query.category,
        tag: input.query.tag,
        include_drafts: sees_drafts(&caller),
        page,
        page_size,
    };
    let (posts, total) = use_cases::list(&open(&state).1, filter).await?;
    Ok(Json(ListResponse {
        items: posts.into_iter().map(Summary::from).collect(),
        total,
        page,
        page_size,
    }))
}

async fn read(
    State(state): State<AppState>,
    caller: OptionalUser,
    input: Input<BySlug>,
) -> Result<Json<Detail>, ApiError> {
    let (_, repository) = open(&state);
    let post = repository
        .get(&input.path.slug, sees_drafts(&caller))
        .await?;
    Ok(Json(post.into()))
}

async fn feed(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    let xml = use_cases::feed(&open(&state).1, &state.settings.public_site_url).await?;
    let content_type = [(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")];
    Ok((content_type, xml))
}

async fn create(
    State(state): State<AppState>,
    Editor(editor): Editor,
    input: Input<Nothing, Nothing, CreateRequest>,
) -> Result<(StatusCode, Json<Detail>), ApiError> {
    let body = input.body;
    let draft = PostDraft {
        title: body.title,
        body_md: body.body_md,
        excerpt: body.excerpt,
        slug: body.slug,
        category_slug: body.category_slug,
        author_user_id: Some(editor.user_id),
        tags: body.tags,
    };
    let (work, repository) = open(&state);
    let post = use_cases::create(&repository, draft).await?;
    work.commit().await?;
    Ok((StatusCode::CREATED, Json(post.into())))
}

async fn publish(
    State(state): State<AppState>,
    _: Editor,
    input: Input<BySlug>,
) -> Result<Json<Detail>, ApiError> {
    let (work, repository) = open(&state);
    let post = use_cases::publish(&repository, &input.path.slug).await?;
    work.commit().await?;
    Ok(Json(post.into()))
}
