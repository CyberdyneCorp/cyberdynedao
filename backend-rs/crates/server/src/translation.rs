//! `translate-academy`, and the workers that translate courses while the service runs.

use std::sync::Arc;

use anyhow::Context;
use cyberdyne_adapters::database;
use cyberdyne_adapters::persistence::academy_translation::{
    PgAcademyTranslations, PgTranslationQueue,
};
use cyberdyne_adapters::settings::Settings;
use cyberdyne_application::academy_translation::worker::{IDLE, Worker, run_pool};
use cyberdyne_application::academy_translation::{select_courses, translate_course};
use cyberdyne_domain::academy_translation::{AcademyTranslations, Report};
use cyberdyne_domain::course_translations::LANGUAGES;
use cyberdyne_http::AppState;
use tokio::sync::watch;

#[derive(clap::Args)]
pub struct Options {
    /// Translate only this course.
    #[arg(long, conflicts_with = "limit")]
    slug: Option<String>,
    /// Translate only the first courses of the catalogue.
    #[arg(long, allow_negative_numbers = true)]
    limit: Option<i64>,
}

impl Options {
    fn scope(&self) -> String {
        match (self.slug.as_deref(), self.limit) {
            (Some(slug), _) if !slug.is_empty() => format!("course '{slug}'"),
            (_, Some(limit)) if limit != 0 => format!("first {limit} course(s)"),
            _ => "the whole catalogue".to_owned(),
        }
    }
}

/// Each course is stored as soon as it is ready, so an interrupted run can be repeated.
pub async fn run(settings: &Settings, options: &Options) -> anyhow::Result<()> {
    if settings.openai_api_key.is_none() {
        println!("No OPENAI_API_KEY configured — nothing to translate.");
        return Ok(());
    }
    let scope = options.scope();
    let languages = &LANGUAGES[1..];
    println!("Translating {scope} into {} …", languages.join(", "));
    let models = crate::models(settings).context("setting up the chat model")?;
    let academy = PgAcademyTranslations(database::connect_lazy(settings)?);
    let courses = academy.courses().await?;
    let mut total = Report::default();
    for course in select_courses(courses, options.slug.as_deref(), options.limit) {
        let report = translate_course(&academy, &*models.chat, course.id, languages).await?;
        tracing::info!(
            course = course.slug,
            translated = report.translated,
            skipped = report.skipped,
            failed = report.failures.len(),
            "academy translate"
        );
        total.merge(report);
    }
    println!(
        "Translation done: {} translated, {} skipped, {} failed.",
        total.translated,
        total.skipped,
        total.failures.len()
    );
    Ok(())
}

/// Ends when `stop` holds `true`, or at once when there is no model to translate with.
pub fn run_workers(
    state: &AppState,
    stop: watch::Receiver<bool>,
) -> impl Future<Output = ()> + use<> {
    let enabled = state.settings.openai_api_key.is_some();
    let count = state.settings.translation_worker_count;
    let worker = Worker {
        queue: Arc::new(PgTranslationQueue(state.pool.clone())),
        academy: Arc::new(PgAcademyTranslations(state.pool.clone())),
        model: state.chat_model.clone(),
        idle: IDLE,
    };
    run_pool(worker, if enabled { count } else { 0 }, stop)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failure should stop the test")]
mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Parser)]
    struct Cli {
        #[command(flatten)]
        options: Options,
    }

    fn parse(arguments: &[&str]) -> Result<Options, clap::Error> {
        let arguments = std::iter::once("translate-academy").chain(arguments.iter().copied());
        Cli::try_parse_from(arguments).map(|cli| cli.options)
    }

    #[test]
    fn a_run_is_scoped_by_slug_or_limit() {
        for (arguments, scope) in [
            (&[][..], "the whole catalogue"),
            (&["--slug", "a"], "course 'a'"),
            (&["--limit", "3"], "first 3 course(s)"),
            (&["--limit", "-1"], "first -1 course(s)"),
        ] {
            assert_eq!(parse(arguments).unwrap().scope(), scope);
        }
        let both = parse(&["--slug", "a", "--limit", "2"]);
        assert_eq!(both.err().unwrap().exit_code(), 2);
    }
}
