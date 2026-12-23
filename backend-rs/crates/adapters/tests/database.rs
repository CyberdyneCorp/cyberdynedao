//! Needs a PostgreSQL server whose user may create databases:
//! `TEST_DATABASE_URL=postgresql://... cargo test -- --include-ignored`
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use cyberdyne_adapters::database::{MIGRATOR, MigrationError, UnitOfWork, migrate};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

/// Runs a test in its own database, dropped afterwards when the test passes.
async fn with_database<F: Future<Output = ()>>(test: impl FnOnce(PgPool) -> F) {
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL is required");
    let server: PgConnectOptions = url.parse().unwrap();
    let admin = PgPool::connect_with(server.clone()).await.unwrap();
    let name = format!("test_{}", Uuid::new_v4().simple());
    sqlx::query(&format!("CREATE DATABASE {name}"))
        .execute(&admin)
        .await
        .unwrap();
    let options = PgPoolOptions::new().max_connections(5);
    let pool = options.connect_with(server.database(&name)).await.unwrap();
    test(pool.clone()).await;
    pool.close().await;
    sqlx::query(&format!("DROP DATABASE {name}"))
        .execute(&admin)
        .await
        .unwrap();
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// What the Python backend leaves behind: its schema, its rows, and Alembic's marker.
async fn build_alembic_database(pool: &PgPool, revision: &str) {
    let baseline = MIGRATOR.iter().next().unwrap();
    sqlx::raw_sql(&baseline.sql).execute(pool).await.unwrap();
    sqlx::raw_sql(&format!(
        "CREATE TABLE alembic_version (version_num varchar(32) PRIMARY KEY);
         INSERT INTO alembic_version VALUES ('{revision}');
         DELETE FROM team_members;"
    ))
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_empty_database_gets_the_baseline_once() {
    with_database(|pool| async move {
        migrate(&pool).await.unwrap();
        migrate(&pool).await.unwrap();
        assert_eq!(count(&pool, "team_members").await, 4);
        assert_eq!(
            count(&pool, "_sqlx_migrations").await,
            MIGRATOR.iter().count() as i64
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_database_at_alembics_head_is_adopted_untouched() {
    with_database(|pool| async move {
        build_alembic_database(&pool, "202606260030").await;
        migrate(&pool).await.unwrap();
        migrate(&pool).await.unwrap();
        // An edited row set proves the baseline did not run again.
        assert_eq!(count(&pool, "team_members").await, 0);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_outdated_alembic_database_is_refused_unchanged() {
    with_database(|pool| async move {
        build_alembic_database(&pool, "202606260029").await;
        let error = migrate(&pool).await.unwrap_err();
        assert!(matches!(
            &error,
            MigrationError::UnexpectedAlembicRevision { found } if found == "202606260029"
        ));
        let bookkeeping: bool =
            sqlx::query_scalar("SELECT to_regclass('public._sqlx_migrations') IS NOT NULL")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(!bookkeeping);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_unit_of_work_is_all_or_nothing() {
    with_database(|pool| async move {
        sqlx::query("CREATE TABLE notes (body text)")
            .execute(&pool)
            .await
            .unwrap();
        for (committed, expected) in [(false, 0), (true, 2)] {
            let work = UnitOfWork::new(pool.clone());
            // Two repositories of one request hold clones of the same unit of work.
            for repository in [work.clone(), work.clone()] {
                let mut session = repository.session().await.unwrap();
                sqlx::query("INSERT INTO notes VALUES ('x')")
                    .execute(session.connection().unwrap())
                    .await
                    .unwrap();
            }
            if committed {
                work.commit().await.unwrap();
            }
            drop(work);
            assert_eq!(count(&pool, "notes").await, expected);
        }
    })
    .await;
}
