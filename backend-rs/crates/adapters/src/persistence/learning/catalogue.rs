use async_trait::async_trait;
use cyberdyne_domain::learning::{
    CatalogueRepository, EntryKind, EntryTranslation, LearningError, LearningModule, LearningPath,
    ModuleChanges, PathChanges,
};
use cyberdyne_domain::storage::StorageError;
use sqlx::FromRow;
use sqlx::types::Json;
use uuid::Uuid;

use crate::database::UnitOfWork;
use crate::persistence::json_text;

pub struct PgCatalogueRepository(pub UnitOfWork);

#[derive(FromRow)]
struct ModuleRow {
    slug: String,
    title: String,
    category: String,
    description: String,
    level: String,
    duration: String,
    icon: String,
    topics: Json<Vec<String>>,
    course_slugs: Json<Vec<String>>,
}

impl From<ModuleRow> for LearningModule {
    fn from(row: ModuleRow) -> Self {
        Self {
            slug: row.slug,
            title: row.title,
            category: row.category,
            description: row.description,
            level: row.level,
            duration: row.duration,
            icon: row.icon,
            topics: row.topics.0,
            course_slugs: row.course_slugs.0,
        }
    }
}

#[derive(FromRow)]
struct PathRow {
    slug: String,
    title: String,
    description: String,
    module_slugs: Json<Vec<String>>,
    estimated_time: String,
    icon: String,
}

impl From<PathRow> for LearningPath {
    fn from(row: PathRow) -> Self {
        Self {
            slug: row.slug,
            title: row.title,
            description: row.description,
            module_slugs: row.module_slugs.0,
            estimated_time: row.estimated_time,
            icon: row.icon,
        }
    }
}

/// The tables of a kind, and the column that links the second to the first.
struct Tables {
    entries: &'static str,
    translations: &'static str,
    link: &'static str,
}

fn tables(kind: EntryKind) -> Tables {
    match kind {
        EntryKind::Module => Tables {
            entries: "learning_modules",
            translations: "learning_module_translations",
            link: "module_slug",
        },
        EntryKind::Path => Tables {
            entries: "learning_paths",
            translations: "learning_path_translations",
            link: "path_slug",
        },
    }
}

/// `None` when nothing needs translating.
pub(super) fn translated(locale: &str) -> Option<&str> {
    Some(locale).filter(|locale| *locale != "en")
}

impl PgCatalogueRepository {
    async fn check_exists(&self, kind: EntryKind, slug: &str) -> Result<(), LearningError> {
        let sql = format!("SELECT 1 FROM {} WHERE slug = $1", tables(kind).entries);
        let query = sqlx::query(&sql).bind(slug);
        let found = self.0.run(async |db| query.fetch_optional(db).await);
        match found.await? {
            Some(_) => Ok(()),
            None => Err(LearningError::not_found(kind, slug)),
        }
    }
}

#[async_trait]
impl CatalogueRepository for PgCatalogueRepository {
    async fn modules(&self, locale: &str) -> Result<Vec<LearningModule>, StorageError> {
        let query = sqlx::query_as::<_, ModuleRow>(
            "SELECT m.slug, coalesce(nullif(t.title, ''), m.title) AS title, m.category,
                    coalesce(nullif(t.description, ''), m.description) AS description,
                    m.level, m.duration, m.icon, m.topics, m.course_slugs
             FROM learning_modules m
             LEFT JOIN learning_module_translations t
                    ON t.module_slug = m.slug AND t.language = $1
             ORDER BY m.sort_order, m.slug",
        )
        .bind(translated(locale));
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(LearningModule::from).collect())
    }

    async fn paths(&self, locale: &str) -> Result<Vec<LearningPath>, StorageError> {
        let query = sqlx::query_as::<_, PathRow>(
            "SELECT p.slug, coalesce(nullif(t.title, ''), p.title) AS title,
                    coalesce(nullif(t.description, ''), p.description) AS description,
                    p.module_slugs, p.estimated_time, p.icon
             FROM learning_paths p
             LEFT JOIN learning_path_translations t ON t.path_slug = p.slug AND t.language = $1
             ORDER BY p.sort_order, p.slug",
        )
        .bind(translated(locale));
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        Ok(rows.into_iter().map(LearningPath::from).collect())
    }

    async fn path(&self, slug: &str) -> Result<LearningPath, LearningError> {
        let query =
            sqlx::query_as::<_, PathRow>("SELECT * FROM learning_paths WHERE slug = $1").bind(slug);
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        row.await?
            .map(LearningPath::from)
            .ok_or_else(|| LearningError::not_found(EntryKind::Path, slug))
    }

    async fn create_module(&self, module: &LearningModule) -> Result<(), LearningError> {
        let query = sqlx::query(
            "INSERT INTO learning_modules (slug, title, category, description, level, duration,
                                           icon, topics, course_slugs, sort_order)
             SELECT $1, $2, $3, $4, $5, $6, $7, $8::json, $9::json,
                    coalesce(max(sort_order), 0) + 1
             FROM learning_modules
             ON CONFLICT (slug) DO NOTHING",
        )
        .bind(&module.slug)
        .bind(&module.title)
        .bind(&module.category)
        .bind(&module.description)
        .bind(&module.level)
        .bind(&module.duration)
        .bind(&module.icon)
        .bind(json_text(&module.topics))
        .bind(json_text(&module.course_slugs));
        let inserted = self.0.run(async |db| query.execute(db).await).await?;
        created(inserted.rows_affected(), EntryKind::Module, &module.slug)
    }

    async fn create_path(&self, path: &LearningPath) -> Result<(), LearningError> {
        let query = sqlx::query(
            "INSERT INTO learning_paths (slug, title, description, module_slugs, estimated_time,
                                         icon, sort_order)
             SELECT $1, $2, $3, $4::json, $5, $6, coalesce(max(sort_order), 0) + 1
             FROM learning_paths
             ON CONFLICT (slug) DO NOTHING",
        )
        .bind(&path.slug)
        .bind(&path.title)
        .bind(&path.description)
        .bind(json_text(&path.module_slugs))
        .bind(&path.estimated_time)
        .bind(&path.icon);
        let inserted = self.0.run(async |db| query.execute(db).await).await?;
        created(inserted.rows_affected(), EntryKind::Path, &path.slug)
    }

    async fn update_module(
        &self,
        slug: &str,
        changes: ModuleChanges,
    ) -> Result<LearningModule, LearningError> {
        let query = sqlx::query_as::<_, ModuleRow>(
            "UPDATE learning_modules
             SET title = coalesce($2, title), category = coalesce($3, category),
                 description = coalesce($4, description), level = coalesce($5, level),
                 duration = coalesce($6, duration), icon = coalesce($7, icon),
                 topics = coalesce($8::json, topics),
                 course_slugs = coalesce($9::json, course_slugs)
             WHERE slug = $1 RETURNING *",
        )
        .bind(slug)
        .bind(changes.title)
        .bind(changes.category)
        .bind(changes.description)
        .bind(changes.level)
        .bind(changes.duration)
        .bind(changes.icon)
        .bind(changes.topics.map(json_text))
        .bind(changes.course_slugs.map(json_text));
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        row.await?
            .map(LearningModule::from)
            .ok_or_else(|| LearningError::not_found(EntryKind::Module, slug))
    }

    async fn update_path(
        &self,
        slug: &str,
        changes: PathChanges,
    ) -> Result<LearningPath, LearningError> {
        let query = sqlx::query_as::<_, PathRow>(
            "UPDATE learning_paths
             SET title = coalesce($2, title), description = coalesce($3, description),
                 module_slugs = coalesce($4::json, module_slugs),
                 estimated_time = coalesce($5, estimated_time), icon = coalesce($6, icon)
             WHERE slug = $1 RETURNING *",
        )
        .bind(slug)
        .bind(changes.title)
        .bind(changes.description)
        .bind(changes.module_slugs.map(json_text))
        .bind(changes.estimated_time)
        .bind(changes.icon);
        let row = self.0.run(async |db| query.fetch_optional(db).await);
        row.await?
            .map(LearningPath::from)
            .ok_or_else(|| LearningError::not_found(EntryKind::Path, slug))
    }

    async fn delete(&self, kind: EntryKind, slug: &str) -> Result<(), LearningError> {
        let sql = format!("DELETE FROM {} WHERE slug = $1", tables(kind).entries);
        let query = sqlx::query(&sql).bind(slug);
        let deleted = self.0.run(async |db| query.execute(db).await).await?;
        match deleted.rows_affected() {
            0 => Err(LearningError::not_found(kind, slug)),
            _ => Ok(()),
        }
    }

    async fn translations(
        &self,
        kind: EntryKind,
        slug: &str,
    ) -> Result<Vec<EntryTranslation>, LearningError> {
        self.check_exists(kind, slug).await?;
        let Tables {
            translations, link, ..
        } = tables(kind);
        let sql = format!(
            "SELECT language, title, description FROM {translations}
             WHERE {link} = $1 ORDER BY language"
        );
        let query = sqlx::query_as::<_, (String, String, String)>(&sql).bind(slug);
        let rows = self.0.run(async |db| query.fetch_all(db).await).await?;
        let translation = |(language, title, description)| EntryTranslation {
            language,
            title,
            description,
        };
        Ok(rows.into_iter().map(translation).collect())
    }

    async fn save_translation(
        &self,
        kind: EntryKind,
        slug: &str,
        translation: &EntryTranslation,
    ) -> Result<(), LearningError> {
        let Tables {
            entries,
            translations,
            link,
        } = tables(kind);
        // Selecting from the entries writes nothing when there is no such entry.
        let sql = format!(
            "INSERT INTO {translations} (id, {link}, language, title, description)
             SELECT $1, slug, $3, $4, $5 FROM {entries} WHERE slug = $2
             ON CONFLICT ({link}, language) DO UPDATE
             SET title = excluded.title, description = excluded.description"
        );
        let query = sqlx::query(&sql)
            .bind(Uuid::new_v4())
            .bind(slug)
            .bind(&translation.language)
            .bind(&translation.title)
            .bind(&translation.description);
        let saved = self.0.run(async |db| query.execute(db).await).await?;
        match saved.rows_affected() {
            0 => Err(LearningError::not_found(kind, slug)),
            _ => Ok(()),
        }
    }

    async fn delete_translation(
        &self,
        kind: EntryKind,
        slug: &str,
        language: &str,
    ) -> Result<(), LearningError> {
        let Tables {
            translations, link, ..
        } = tables(kind);
        let sql = format!("DELETE FROM {translations} WHERE {link} = $1 AND language = $2");
        let query = sqlx::query(&sql).bind(slug).bind(language);
        let deleted = self.0.run(async |db| query.execute(db).await).await?;
        match deleted.rows_affected() {
            0 => Err(LearningError::TranslationNotFound {
                kind,
                slug: slug.to_owned(),
                language: language.to_owned(),
            }),
            _ => Ok(()),
        }
    }
}

fn created(rows: u64, kind: EntryKind, slug: &str) -> Result<(), LearningError> {
    match rows {
        0 => Err(LearningError::Duplicate {
            kind,
            slug: slug.to_owned(),
        }),
        _ => Ok(()),
    }
}
