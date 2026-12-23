//! Applies the version-controlled Academy content to the database.

use std::path::PathBuf;

use anyhow::Context;
use chrono::Utc;
use cyberdyne_adapters::content;
use cyberdyne_adapters::database::{self, PgPool, UnitOfWork};
use cyberdyne_adapters::persistence::academy_seed::PgAcademySeedRepository;
use cyberdyne_adapters::settings::Settings;
use cyberdyne_application::academy_seed as use_cases;
use cyberdyne_domain::academy_seed::AcademyContent;

#[derive(clap::Args)]
pub struct Options {
    /// Do nothing when SEED_ACADEMY_ON_BOOT is false, so that a release step can seed instead.
    #[arg(long)]
    on_boot: bool,
    /// Folder of the Academy content.
    #[arg(long, env = "ACADEMY_CONTENT", default_value = "content")]
    content: PathBuf,
}

impl Options {
    fn should_run(&self, settings: &Settings) -> bool {
        !self.on_boot || settings.seed_academy_on_boot
    }
}

pub async fn run(settings: &Settings, options: &Options) -> anyhow::Result<()> {
    if !options.should_run(settings) {
        tracing::info!(
            "academy seed skipped on boot (SEED_ACADEMY_ON_BOOT=false); \
             run it as a release step instead"
        );
        return Ok(());
    }
    let content = content::load(&options.content).context("reading the Academy content")?;
    let pool = database::connect_lazy(settings)?;
    let summary = apply(&pool, &content).await?;
    println!("Academy seed applied:");
    for line in summary {
        println!("  • {line}");
    }
    Ok(())
}

/// Courses are committed before categories, so that a fault in the latter does not hide them.
async fn apply(pool: &PgPool, content: &AcademyContent) -> anyhow::Result<Vec<String>> {
    let work = UnitOfWork::new(pool.clone());
    let repository = PgAcademySeedRepository(work.clone());
    let mut summary = use_cases::seed_courses(&repository, content, Utc::now()).await?;
    work.commit().await?;

    let work = UnitOfWork::new(pool.clone());
    let repository = PgAcademySeedRepository(work.clone());
    let done = use_cases::seed_categories(&repository, content, Utc::now()).await?;
    work.commit().await?;
    summary.push(format!(
        "categories: {} ensured, {} courses categorized",
        done.categories, done.courses
    ));
    Ok(summary)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failure should stop the test")]
mod tests {
    use clap::Parser;
    use cyberdyne_domain::academy_seed::{
        CategoryRule, SeedCategory, SeedCourse, SeedLesson, SeedOption, SeedQuestion, SeedQuiz,
    };
    use cyberdyne_domain::courses::{CourseLevel, LessonType};
    use cyberdyne_testkit::with_service;
    use uuid::Uuid;

    use super::*;

    #[derive(clap::Parser)]
    struct Cli {
        #[command(flatten)]
        options: Options,
    }

    #[test]
    fn only_a_boot_can_be_told_to_skip() {
        let options = |args: &[&str]| {
            let args = ["seed"].iter().chain(args);
            Cli::try_parse_from(args).unwrap().options
        };
        let settings = |flag: Option<&str>| {
            let var = flag.map(|flag| ("SEED_ACADEMY_ON_BOOT".to_owned(), flag.to_owned()));
            Settings::from_vars(var).unwrap()
        };
        assert!(!options(&["--on-boot"]).should_run(&settings(Some("false"))));
        assert!(options(&["--on-boot"]).should_run(&settings(Some("true"))));
        assert!(options(&["--on-boot"]).should_run(&settings(None)));
        assert!(options(&[]).should_run(&settings(Some("false"))));
    }

    fn course(slug: &str, body: &str) -> SeedCourse {
        let intro = SeedLesson {
            title: "Intro".to_owned(),
            lesson_type: LessonType::Text,
            text_body: Some(body.to_owned()),
            content_url: None,
            duration: None,
            quiz: None,
        };
        let option = |text: &str, is_correct| SeedOption {
            text: text.to_owned(),
            is_correct,
        };
        let question = SeedQuestion {
            prompt: format!("What is {body}?"),
            explanation: String::new(),
            options: vec![option("this", true), option("that", false)],
        };
        let quiz = SeedLesson {
            title: "Quiz: Intro".to_owned(),
            lesson_type: LessonType::Quiz,
            text_body: None,
            quiz: Some(SeedQuiz {
                passing_score: 70,
                questions: vec![question],
            }),
            ..intro.clone()
        };
        SeedCourse {
            slug: slug.to_owned(),
            title: slug.to_owned(),
            description: "d".to_owned(),
            level: CourseLevel::Beginner,
            lessons: vec![intro, quiz],
        }
    }

    fn content(body: &str) -> AcademyContent {
        let category = |slug: &str, parent: Option<&str>| SeedCategory {
            slug: slug.to_owned(),
            name: slug.to_owned(),
            icon: String::new(),
            sort_order: 0,
            parent: parent.map(str::to_owned),
        };
        AcademyContent {
            courses: vec![course("alpha-one", body), course("other", body)],
            categories: vec![category("group", None), category("leaf", Some("group"))],
            category_rules: vec![CategoryRule {
                category: "leaf".to_owned(),
                slugs: Vec::new(),
                prefixes: vec!["alpha-".to_owned()],
            }],
        }
    }

    /// Every id the content owns, which translations and progress refer to.
    async fn ids(pool: &PgPool) -> Vec<Uuid> {
        let query = "SELECT id FROM courses UNION ALL SELECT id FROM lessons \
                     UNION ALL SELECT id FROM quiz_questions UNION ALL SELECT id FROM quiz_options \
                     UNION ALL SELECT id FROM categories ORDER BY 1";
        sqlx::query_scalar(query).fetch_all(pool).await.unwrap()
    }

    async fn text(pool: &PgPool, query: &str) -> Option<String> {
        sqlx::query_scalar(query).fetch_one(pool).await.unwrap()
    }

    #[tokio::test]
    #[ignore = "needs TEST_DATABASE_URL"]
    async fn seeding_again_updates_in_place() {
        with_service(|client, pool| async move {
            let first = apply(&pool, &content("old")).await.unwrap();
            assert_eq!(
                first,
                [
                    "alpha-one: created (+2 lessons, 0 updated, 2 total, 1 quizzes)",
                    "other: created (+2 lessons, 0 updated, 2 total, 1 quizzes)",
                    "categories: 2 ensured, 1 courses categorized",
                ]
            );
            let before = ids(&pool).await;
            sqlx::query(
                "INSERT INTO lesson_translations \
                 (id, lesson_id, language, title, text_body, source_hash) \
                 SELECT gen_random_uuid(), id, 'es', 'Introducción', 'viejo', 'h' FROM lessons",
            )
            .execute(&pool)
            .await
            .unwrap();
            let lesson = text(&pool, "SELECT min(l.id::text) FROM lessons l")
                .await
                .unwrap();
            let slug = text(
                &pool,
                "SELECT c.slug FROM courses c JOIN lessons l ON l.course_id = c.id \
                 WHERE l.id = (SELECT min(id::text)::uuid FROM lessons)",
            );
            let path = format!(
                "/api/v1/courses/{}/lessons/{lesson}/progress",
                slug.await.unwrap()
            );
            let learner = client.with_token(format!("user:{}", Uuid::from_u128(5)));
            let progress = learner
                .put(&path, serde_json::json!({ "percent": 100 }))
                .await;
            assert_eq!(progress.status, 200);

            let second = apply(&pool, &content("new")).await.unwrap();
            assert_eq!(
                second[0],
                "alpha-one: updated (+0 lessons, 2 updated, 2 total, 1 quizzes)"
            );
            assert_eq!(second[2], "categories: 2 ensured, 0 courses categorized");
            assert_eq!(ids(&pool).await, before);
            let counts = "SELECT (SELECT count(*) FROM lesson_translations)::text || ' ' || \
                          (SELECT count(*) FROM lesson_progress)::text";
            assert_eq!(text(&pool, counts).await.unwrap(), "4 1");
            let read = learner.get("/api/v1/courses/alpha-one").await.json();
            assert_eq!(read["lessons"][0]["textBody"], "new");
            let prompt = "SELECT DISTINCT prompt FROM quiz_questions";
            assert_eq!(text(&pool, prompt).await.unwrap(), "What is new?");
        })
        .await;
    }

    #[tokio::test]
    #[ignore = "needs TEST_DATABASE_URL"]
    async fn an_editors_filing_of_courses_stays() {
        with_service(|client, pool| async move {
            apply(&pool, &content("x")).await.unwrap();
            let parent = "SELECT p.slug FROM categories c JOIN categories p ON p.id = c.parent_id \
                          WHERE c.slug = 'leaf'";
            assert_eq!(text(&pool, parent).await.unwrap(), "group");
            let category = async |slug: &str| {
                let read = client.get(&format!("/api/v1/courses/{slug}")).await.json();
                read["category"]["slug"].as_str().map(str::to_owned)
            };
            assert_eq!(category("alpha-one").await.as_deref(), Some("leaf"));
            assert_eq!(category("other").await, None);

            for query in [
                "UPDATE courses SET category_id = (SELECT id FROM categories WHERE slug = 'group')",
                "UPDATE categories SET name = 'Renamed' WHERE slug = 'leaf'",
            ] {
                sqlx::query(query).execute(&pool).await.unwrap();
            }
            apply(&pool, &content("x")).await.unwrap();
            assert_eq!(category("alpha-one").await.as_deref(), Some("group"));
            let name = "SELECT name FROM categories WHERE slug = 'leaf'";
            assert_eq!(text(&pool, name).await.unwrap(), "Renamed");
        })
        .await;
    }
}
