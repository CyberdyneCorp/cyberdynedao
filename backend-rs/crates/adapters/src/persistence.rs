//! Repositories over PostgreSQL. Each holds a clone of the request's unit of work.

pub mod academy_seed;
pub mod academy_translation;
pub mod achievements;
pub mod activity;
pub mod analytics;
pub mod blog;
pub mod bookmarks;
pub mod chat;
pub mod concepts;
pub mod content;
pub mod course_demand;
pub mod courses;
mod cursor;
pub mod feedback;
pub mod leads;
pub mod learning;
pub mod lesson_notes;
pub mod marketplace;
pub mod notebook;
pub mod quizzes;
pub mod quota;
pub mod recommendations;
pub mod skills;
pub mod toolbox;
pub mod uploads;

use std::str::FromStr;

use cyberdyne_domain::storage::StorageError;
use serde::Serialize;
use serde_json::json;

/// Reads a name the domain knows from a text column.
fn known<T>(name: &str) -> Result<T, StorageError>
where
    T: FromStr<Err: std::error::Error + Send + Sync + 'static>,
{
    name.parse().map_err(StorageError::new)
}

/// For `json` columns, bound as `$1::json`. Binding `sqlx::types::Json` goes through `jsonb`,
/// which reorders keys and refuses `\u0000`.
fn json_text(value: impl Serialize) -> String {
    json!(value).to_string()
}
