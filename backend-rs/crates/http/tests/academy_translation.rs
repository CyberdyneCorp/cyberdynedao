//! The queue and the store of translations in PostgreSQL, and workers over both.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{TimeDelta, Utc};
use cyberdyne_adapters::database::UnitOfWork;
use cyberdyne_adapters::persistence::academy_translation::{
    PgAcademyTranslations, PgTranslationQueue,
};
use cyberdyne_adapters::persistence::courses::PgCourseTranslationRepository;
use cyberdyne_application::academy_translation::digest;
use cyberdyne_application::academy_translation::worker::{Worker, run_pool};
use cyberdyne_domain::academy_translation::{
    AcademyTranslations, MAX_ATTEMPTS, PassageKind, Translation, TranslationQueue,
};
use cyberdyne_domain::ai_chat::llm::{ChatModel, LlmChunk, LlmRequest, LlmResponse, ProviderError};
use cyberdyne_domain::course_translations::CourseTranslationRepository;
use cyberdyne_testkit::with_service;
use futures_core::stream::BoxStream;
use sqlx::PgPool;
use tokio::sync::watch;
use uuid::Uuid;

const COURSE: Uuid = Uuid::from_u128(1);
const LESSON: Uuid = Uuid::from_u128(12);
const QUESTION: Uuid = Uuid::from_u128(21);
const OPTION: Uuid = Uuid::from_u128(31);

/// A draft course with a lesson and, before it in the table but not in order, a quiz.
const CONTENT: &str = "
    INSERT INTO courses (id, slug, title, description, level, created_at)
        VALUES (n(1), 'alg', 'Algebra', 'Learn', 'Beginner', now());
    INSERT INTO lessons (id, course_id, title, lesson_type, text_body, sort_order, created_at)
        VALUES (n(11), n(1), 'Check', 'quiz', NULL, 1, now()),
               (n(12), n(1), 'Intro', 'text', 'Some `code`', 0, now());
    INSERT INTO quizzes (id, lesson_id, created_at) VALUES (n(20), n(11), now());
    INSERT INTO quiz_questions (id, quiz_id, prompt, explanation, sort_order)
        VALUES (n(22), n(20), 'Second?', '', 1), (n(21), n(20), 'First?', 'Because', 0);
    INSERT INTO quiz_options (id, question_id, text, sort_order)
        VALUES (n(32), n(21), 'b', 1), (n(31), n(21), 'a', 0), (n(33), n(22), 'c', 0);";

async fn execute(pool: &PgPool, sql: &str) {
    sqlx::raw_sql(sql).execute(pool).await.unwrap();
}

async fn count(pool: &PgPool, rows: &str) -> i64 {
    let query = format!("SELECT count(*) FROM {rows}");
    sqlx::query_scalar(&query).fetch_one(pool).await.unwrap()
}

/// The course [`COURSE`], in an empty database.
async fn with_course<F: Future<Output = ()>>(test: impl FnOnce(PgPool) -> F) {
    with_service(|_, pool| async move {
        let number = "CREATE FUNCTION n(int) RETURNS uuid LANGUAGE sql
                      AS $$ SELECT lpad(to_hex($1), 32, '0')::uuid $$";
        execute(&pool, number).await;
        execute(&pool, CONTENT).await;
        test(pool).await;
    })
    .await;
}

/// Queued a second apart, so that their order is certain.
async fn enqueue(pool: &PgPool, slugs: &[String]) {
    let work = UnitOfWork::new(pool.clone());
    let jobs = PgCourseTranslationRepository(work.clone());
    for (place, slug) in slugs.iter().enumerate() {
        let moment = Utc::now() + TimeDelta::seconds(place as i64);
        jobs.enqueue(slug, "es", moment).await.unwrap();
    }
    work.commit().await.unwrap();
}

async fn job(pool: &PgPool) -> (String, i32, Option<String>) {
    sqlx::query_as("SELECT status, attempts, error FROM translation_jobs")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Takes a moment to answer, and notes whether anyone was in a transaction meanwhile.
struct Model {
    pool: PgPool,
    delay: Duration,
    calls: AtomicUsize,
    transactions: AtomicUsize,
}

impl Model {
    fn new(pool: &PgPool, delay: Duration) -> Arc<Self> {
        Arc::new(Self {
            pool: pool.clone(),
            delay,
            calls: AtomicUsize::new(0),
            transactions: AtomicUsize::new(0),
        })
    }
}

#[async_trait]
impl ChatModel for Model {
    async fn complete(&self, request: LlmRequest<'_>) -> Result<LlmResponse, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let open = "pg_stat_activity WHERE datname = current_database()
                    AND state LIKE 'idle in transaction%'";
        let open = count(&self.pool, open).await as usize;
        self.transactions.fetch_add(open, Ordering::SeqCst);
        tokio::time::sleep(self.delay).await;
        Ok(LlmResponse {
            content: format!("[T] {}", request.messages[0].content),
            ..LlmResponse::default()
        })
    }

    fn stream<'a>(&'a self, _: LlmRequest<'a>) -> BoxStream<'a, Result<LlmChunk, ProviderError>> {
        unimplemented!("not used")
    }
}

fn worker(pool: &PgPool, model: &Arc<Model>) -> Worker {
    Worker {
        queue: Arc::new(PgTranslationQueue(pool.clone())),
        academy: Arc::new(PgAcademyTranslations(pool.clone())),
        model: model.clone(),
        idle: Duration::from_millis(10),
    }
}

async fn until_none(pool: &PgPool, rows: &str) {
    let wait = async {
        while count(pool, rows).await > 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let waited = tokio::time::timeout(Duration::from_secs(20), wait).await;
    waited.unwrap();
}

fn translation(kind: PassageKind, id: Uuid, language: &str, title: &str) -> Translation {
    let body = (kind != PassageKind::Option).then(|| "body".to_owned());
    Translation {
        kind,
        id,
        language: language.to_owned(),
        title: title.to_owned(),
        body,
        source_hash: digest(title),
    }
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn passages_come_in_reading_order_with_their_last_source() {
    with_course(|pool| async move {
        let academy = PgAcademyTranslations(pool);
        let courses = academy.courses().await.unwrap();
        assert_eq!(
            academy.find_course("alg").await.unwrap(),
            Some(courses[0].clone())
        );
        assert_eq!(academy.find_course("ghost").await.unwrap(), None);

        let lesson = translation(PassageKind::Lesson, LESSON, "es", "Hola");
        academy.save(&[lesson]).await.unwrap();
        let passages = academy.passages(COURSE, "es").await.unwrap();
        let titles: Vec<_> = passages.iter().map(|p| p.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Algebra", "Intro", "Check", "First?", "a", "b", "Second?", "c"
            ]
        );
        let translated: Vec<_> = passages
            .iter()
            .filter(|p| p.translated_from.is_some())
            .collect();
        assert_eq!(translated.len(), 1);
        assert_eq!(translated[0].translated_from, Some(digest("Hola")));
        let bodies: Vec<_> = passages[..5].iter().map(|p| p.body.as_deref()).collect();
        assert_eq!(
            bodies,
            [
                Some("Learn"),
                Some("Some `code`"),
                None,
                Some("Because"),
                None
            ]
        );
        let french = academy.passages(COURSE, "fr").await.unwrap();
        assert!(
            french
                .iter()
                .all(|passage| passage.translated_from.is_none())
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn saving_again_replaces_and_a_failure_saves_nothing() {
    with_course(|pool| async move {
        let academy = PgAcademyTranslations(pool.clone());
        let long = "Título ".repeat(80);
        for title in ["old", &long] {
            let rows = [
                translation(PassageKind::Course, COURSE, "es", title),
                translation(PassageKind::Course, COURSE, "fr", title),
                translation(PassageKind::Lesson, LESSON, "es", title),
                translation(PassageKind::Question, QUESTION, "es", title),
                translation(PassageKind::Option, OPTION, "es", title),
            ];
            academy.save(&rows).await.unwrap();
        }
        let hash = digest(&long);
        for (rows, expected) in [
            (
                "course_translations WHERE title = $1 AND description = 'body'",
                2,
            ),
            (
                "lesson_translations WHERE title = $1 AND text_body = 'body'",
                1,
            ),
            (
                "quiz_question_translations WHERE prompt = $1 AND explanation = 'body'",
                1,
            ),
            ("quiz_option_translations WHERE text = $1", 1),
        ] {
            let query = format!("SELECT count(*) FROM {rows} AND source_hash = $2");
            let query = sqlx::query_scalar::<_, i64>(&query).bind(&long).bind(&hash);
            assert_eq!(query.fetch_one(&pool).await.unwrap(), expected, "{rows}");
        }

        let deleted_meanwhile = Uuid::from_u128(99);
        let rows = [
            translation(PassageKind::Course, COURSE, "pt-BR", "x"),
            translation(PassageKind::Lesson, deleted_meanwhile, "pt-BR", "x"),
        ];
        assert!(academy.save(&rows).await.is_err());
        assert_eq!(
            count(&pool, "course_translations WHERE language = 'pt-BR'").await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_job_is_claimed_oldest_first_and_finished() {
    with_service(|_, pool| async move {
        enqueue(&pool, &["first".to_owned(), "second".to_owned()]).await;
        let queue = PgTranslationQueue(pool.clone());
        let first = queue.claim().await.unwrap().unwrap();
        let second = queue.claim().await.unwrap().unwrap();
        assert_eq!(
            (first.course_slug.as_str(), first.language.as_str()),
            ("first", "es")
        );
        assert_eq!(second.course_slug, "second");
        assert_eq!(queue.claim().await.unwrap(), None);
        queue.finish(first.id).await.unwrap();
        assert_eq!(
            queue.release_all().await.unwrap(),
            1,
            "a finished job stays so"
        );
        assert_eq!(queue.claim().await.unwrap().unwrap().id, second.id);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn failures_are_counted_and_releases_are_not() {
    with_service(|_, pool| async move {
        enqueue(&pool, &["alg".to_owned()]).await;
        let queue = PgTranslationQueue(pool.clone());
        let id = queue.claim().await.unwrap().unwrap().id;
        queue.release(id).await.unwrap();
        assert_eq!(job(&pool).await, ("pending".to_owned(), 0, None));
        for attempt in 1..=MAX_ATTEMPTS {
            assert_eq!(queue.claim().await.unwrap().unwrap().attempts, attempt - 1);
            queue.fail(id, "bo\0om").await.unwrap();
        }
        let failed = ("failed".to_owned(), MAX_ATTEMPTS, Some("boom".to_owned()));
        assert_eq!(job(&pool).await, failed);
        assert_eq!(queue.claim().await.unwrap(), None);
        queue.release(id).await.unwrap();
        assert_eq!(job(&pool).await, failed, "only running jobs are given back");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn concurrent_claims_never_share_a_job() {
    with_service(|_, pool| async move {
        let slugs: Vec<_> = (0..40).map(|number| format!("c{number}")).collect();
        enqueue(&pool, &slugs).await;
        let claimers = (0..8).map(|_| {
            let queue = PgTranslationQueue(pool.clone());
            tokio::spawn(async move {
                let mut claimed = Vec::new();
                while let Some(job) = queue.claim().await.unwrap() {
                    claimed.push(job.id);
                }
                claimed
            })
        });
        let mut claimed = Vec::new();
        for claimer in claimers.collect::<Vec<_>>() {
            claimed.extend(claimer.await.unwrap());
        }
        assert_eq!(claimed.len(), 40);
        assert_eq!(claimed.iter().collect::<HashSet<_>>().len(), 40);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_claim_passes_over_a_job_another_replica_is_claiming() {
    with_service(|_, pool| async move {
        enqueue(&pool, &["first".to_owned(), "second".to_owned()]).await;
        let mut other = pool.begin().await.unwrap();
        sqlx::query("SELECT 1 FROM translation_jobs WHERE course_slug = 'first' FOR UPDATE")
            .execute(&mut *other)
            .await
            .unwrap();
        let queue = PgTranslationQueue(pool.clone());
        let claim = tokio::time::timeout(Duration::from_secs(5), queue.claim());
        assert_eq!(claim.await.unwrap().unwrap().unwrap().course_slug, "second");
        other.rollback().await.unwrap();
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn workers_translate_outside_transactions_and_skip_the_unchanged() {
    with_course(|pool| async move {
        enqueue(&pool, &["alg".to_owned()]).await;
        let model = Model::new(&pool, Duration::from_millis(1));
        let (_stop, stopped) = watch::channel(false);
        let worker = worker(&pool, &model);
        assert!(worker.run_once(&stopped).await.unwrap());
        assert_eq!(job(&pool).await, ("done".to_owned(), 0, None));
        assert_eq!(model.transactions.load(Ordering::SeqCst), 0);
        let lesson = "lesson_translations WHERE text_body = '[T] Some `code`'";
        assert_eq!(count(&pool, lesson).await, 1);
        assert_eq!(count(&pool, "quiz_option_translations").await, 3);

        let asked = model.calls.load(Ordering::SeqCst);
        assert_eq!(asked, 11, "the texts that are not blank");
        execute(
            &pool,
            "UPDATE quiz_questions SET explanation = 'New' WHERE id = n(22)",
        )
        .await;
        enqueue(&pool, &["alg".to_owned()]).await;
        worker.run_once(&stopped).await.unwrap();
        let again = model.calls.load(Ordering::SeqCst) - asked;
        assert_eq!(again, 2, "both texts of the changed question");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_job_survives_a_crash_in_the_middle() {
    with_course(|pool| async move {
        enqueue(&pool, &["alg".to_owned()]).await;
        let slow = Model::new(&pool, Duration::from_millis(100));
        let (_stop, stopped) = watch::channel(false);
        let crashing = tokio::spawn(run_pool(worker(&pool, &slow), 1, stopped.clone()));
        while slow.calls.load(Ordering::SeqCst) < 3 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        crashing.abort();
        assert!(crashing.await.unwrap_err().is_cancelled());
        assert_eq!(job(&pool).await.0, "running");
        assert_eq!(count(&pool, "course_translations").await, 0);

        let model = Model::new(&pool, Duration::ZERO);
        let restarted = tokio::spawn(run_pool(worker(&pool, &model), 4, stopped));
        until_none(&pool, "translation_jobs WHERE status <> 'done'").await;
        restarted.abort();
        assert_eq!(job(&pool).await, ("done".to_owned(), 0, None));
        assert_eq!(model.calls.load(Ordering::SeqCst), 11);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_shutdown_returns_jobs_to_the_queue() {
    with_course(|pool| async move {
        enqueue(&pool, &["alg".to_owned()]).await;
        let slow = Model::new(&pool, Duration::from_secs(60));
        let (stop, stopped) = watch::channel(false);
        let workers = tokio::spawn(run_pool(worker(&pool, &slow), 4, stopped));
        while slow.calls.load(Ordering::SeqCst) < 1 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        stop.send_replace(true);
        let ended = tokio::time::timeout(Duration::from_secs(5), workers).await;
        ended.unwrap().unwrap();
        assert_eq!(job(&pool).await, ("pending".to_owned(), 0, None));
    })
    .await;
}
