//! Connection pool, per-request unit of work, and migrations.

use std::sync::Arc;
use std::time::Duration;

use sqlx::migrate::{Migrate, Migrator};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, Postgres, Transaction};
pub use sqlx::{Error as DatabaseError, PgPool};
use tokio::sync::{Mutex, MutexGuard};

use cyberdyne_domain::storage::StorageError;
use tracing::Instrument;

use crate::settings::Settings;

pub static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

/// The last revision written by the Python backend; `0001_baseline.sql` reproduces it.
const ALEMBIC_HEAD: &str = "202606260030";

const PING_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    #[error(
        "database is at Alembic revision {found}, expected {ALEMBIC_HEAD}; \
         run the Python backend's migrations first"
    )]
    UnexpectedAlembicRevision { found: String },
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Migration(#[from] sqlx::migrate::MigrateError),
}

pub fn connect_lazy(settings: &Settings) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(settings.database_pool_size + settings.database_max_overflow)
        .acquire_timeout(Duration::from_secs(30))
        .connect_lazy(&settings.postgres_url())
}

/// Proves the database answers, soon: the pool alone would keep retrying a refused connection
/// for as long as a request may wait for one, which stalls probes and startup.
pub async fn ping(pool: &PgPool) -> Result<(), sqlx::Error> {
    let query = sqlx::query("SELECT 1").execute(pool);
    let answer = tokio::time::timeout(PING_TIMEOUT, query).await;
    answer.map_err(|_| sqlx::Error::PoolTimedOut)?.map(drop)
}

/// Adopts a database built by Alembic, then applies whatever is pending.
pub async fn migrate(pool: &PgPool) -> Result<(), MigrationError> {
    adopt_alembic_database(pool).await?;
    MIGRATOR.run(pool).await?;
    Ok(())
}

async fn adopt_alembic_database(pool: &PgPool) -> Result<(), MigrationError> {
    let mut connection = pool.acquire().await?;
    let has_alembic: bool =
        sqlx::query_scalar("SELECT to_regclass('public.alembic_version') IS NOT NULL")
            .fetch_one(&mut *connection)
            .await?;
    if !has_alembic {
        return Ok(());
    }
    let found: Option<String> = sqlx::query_scalar("SELECT version_num FROM alembic_version")
        .fetch_optional(&mut *connection)
        .await?;
    if found.as_deref() != Some(ALEMBIC_HEAD) {
        let found = found.unwrap_or_else(|| "none".to_owned());
        return Err(MigrationError::UnexpectedAlembicRevision { found });
    }

    connection.ensure_migrations_table().await?;
    let Some(baseline) = MIGRATOR.iter().next() else {
        return Ok(());
    };
    let mut transaction = connection.begin().await?;
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) \
         VALUES ($1, $2, true, $3, 0) ON CONFLICT (version) DO NOTHING",
    )
    .bind(baseline.version)
    .bind(baseline.description.as_ref())
    .bind(baseline.checksum.as_ref())
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(())
}

/// One transaction shared by every repository of a request.
///
/// It opens on first use, so routes that never touch the database never take a connection.
/// Dropping it without [`UnitOfWork::commit`] rolls everything back.
#[derive(Clone)]
pub struct UnitOfWork {
    pool: PgPool,
    transaction: Arc<Mutex<Option<Transaction<'static, Postgres>>>>,
}

/// Exclusive use of the request's connection for the duration of one query.
pub struct Session<'a>(MutexGuard<'a, Option<Transaction<'static, Postgres>>>);

impl UnitOfWork {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            transaction: Arc::default(),
        }
    }

    pub async fn session(&self) -> Result<Session<'_>, sqlx::Error> {
        let mut guard = self.transaction.lock().await;
        if guard.is_none() {
            *guard = Some(self.pool.begin().await?);
        }
        Ok(Session(guard))
    }

    pub async fn commit(&self) -> Result<(), sqlx::Error> {
        match self.transaction.lock().await.take() {
            Some(transaction) => transaction.commit().await,
            None => Ok(()),
        }
    }
}

impl UnitOfWork {
    /// Runs one query step on the request's connection.
    pub(crate) async fn run<T>(
        &self,
        query: impl AsyncFnOnce(&mut sqlx::PgConnection) -> Result<T, sqlx::Error>,
    ) -> Result<T, StorageError> {
        let mut session = self.session().await.map_err(StorageError::new)?;
        // The span is what times database work in a trace.
        query(session.connection().map_err(StorageError::new)?)
            .instrument(tracing::info_span!("query", sentry.op = "db"))
            .await
            .map_err(StorageError::new)
    }
}

impl Session<'_> {
    /// Fails only if the unit of work was committed while this session was alive, which the
    /// lock prevents.
    pub fn connection(&mut self) -> Result<&mut sqlx::PgConnection, sqlx::Error> {
        self.0.as_deref_mut().ok_or(sqlx::Error::PoolClosed)
    }
}
