//! `apply-track`: creates or extends learning paths on a deployed Academy from a file such as
//! `content/tracks/civil-engineering.toml`.
//!
//! Safe to repeat. Existing modules are kept, and paths only gain the modules they lack, in
//! their current order.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use anyhow::{Context, ensure};
use reqwest::{Method, StatusCode};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::academy_api::AcademyApi;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Track {
    /// An existing path that gains every module of this file.
    extends: Option<String>,
    #[serde(default)]
    paths: Vec<Entry>,
    #[serde(default)]
    modules: Vec<Entry>,
    /// Courses to put first in existing modules.
    #[serde(default)]
    intro_courses: Vec<IntroCourse>,
}

/// A module or path: the fields of the API's request, plus translations by language.
#[derive(Debug, Deserialize)]
struct Entry {
    slug: String,
    #[serde(default)]
    translations: BTreeMap<String, Value>,
    #[serde(flatten)]
    fields: Map<String, Value>,
}

#[derive(Debug, Deserialize)]
struct IntroCourse {
    module: String,
    course: String,
}

impl Track {
    fn parse(text: &str) -> anyhow::Result<Self> {
        let track: Self = toml::from_str(text)?;
        let mut defined = HashSet::new();
        for module in &track.modules {
            ensure!(
                defined.insert(&module.slug),
                "module {} is defined twice",
                module.slug
            );
            let bundles_courses = !strings(&module.fields, "courseSlugs").is_empty();
            let required = track.extends.is_some();
            ensure!(
                bundles_courses || !required,
                "module {} bundles no course",
                module.slug
            );
        }
        for path in &track.paths {
            let modules = strings(&path.fields, "moduleSlugs");
            let unknown: Vec<_> = modules
                .iter()
                .filter(|slug| !defined.contains(slug))
                .collect();
            ensure!(
                unknown.is_empty(),
                "path {} uses undefined modules {unknown:?}",
                path.slug
            );
        }
        Ok(track)
    }
}

impl Entry {
    fn payload(&self) -> Value {
        let mut fields = self.fields.clone();
        fields.insert("slug".to_owned(), self.slug.as_str().into());
        Value::Object(fields)
    }
}

pub async fn apply(api: &AcademyApi, file: &Path) -> anyhow::Result<()> {
    let text = std::fs::read_to_string(file).with_context(|| file.display().to_string())?;
    let track = Track::parse(&text).with_context(|| file.display().to_string())?;
    for module in &track.modules {
        create(api, "modules", module).await?;
        translate(api, "modules", module).await?;
    }
    for path in &track.paths {
        if !create(api, "paths", path).await? {
            append_modules(api, &path.slug, &strings(&path.fields, "moduleSlugs")).await?;
        }
        translate(api, "paths", path).await?;
    }
    if let Some(path) = &track.extends {
        let modules: Vec<_> = track
            .modules
            .iter()
            .map(|module| module.slug.clone())
            .collect();
        append_modules(api, path, &modules).await?;
    }
    for intro in &track.intro_courses {
        prepend_course(api, intro).await?;
    }
    println!("Done.");
    Ok(())
}

/// Returns whether it was created; `false` means it already existed.
async fn create(api: &AcademyApi, kind: &str, entry: &Entry) -> anyhow::Result<bool> {
    let (status, body) = api
        .learning(Method::POST, kind, Some(&entry.payload()))
        .await?;
    let created = status.is_success();
    ensure!(
        created || status == StatusCode::CONFLICT,
        "{kind} {}: {status} {body}",
        entry.slug
    );
    println!(
        "  {kind} {}: {}",
        entry.slug,
        if created { "created" } else { "exists" }
    );
    Ok(created)
}

async fn translate(api: &AcademyApi, kind: &str, entry: &Entry) -> anyhow::Result<()> {
    for (language, fields) in &entry.translations {
        let path = format!("{kind}/{}/translations/{language}", entry.slug);
        let (status, body) = api.learning(Method::PUT, &path, Some(fields)).await?;
        ensure!(status.is_success(), "{path}: {status} {body}");
        println!("  {path}: saved");
    }
    Ok(())
}

async fn append_modules(api: &AcademyApi, path: &str, wanted: &[String]) -> anyhow::Result<()> {
    let current = current_list(api, "paths", path, "moduleSlugs").await?;
    let absent = wanted.iter().filter(|slug| !current.contains(slug));
    let merged: Vec<_> = current.iter().chain(absent).cloned().collect();
    save_list(api, "paths", path, "moduleSlugs", &current, &merged).await
}

async fn prepend_course(api: &AcademyApi, intro: &IntroCourse) -> anyhow::Result<()> {
    let current = current_list(api, "modules", &intro.module, "courseSlugs").await?;
    let mut merged = current.clone();
    if !current.contains(&intro.course) {
        merged.insert(0, intro.course.clone());
    }
    save_list(
        api,
        "modules",
        &intro.module,
        "courseSlugs",
        &current,
        &merged,
    )
    .await
}

async fn current_list(
    api: &AcademyApi,
    kind: &str,
    slug: &str,
    field: &str,
) -> anyhow::Result<Vec<String>> {
    let (status, body) = api.learning(Method::GET, kind, None).await?;
    ensure!(status.is_success(), "listing {kind}: {status} {body}");
    let mut entries = body
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_object);
    let entry = entries.find(|entry| entry["slug"] == slug);
    Ok(strings(
        entry.with_context(|| format!("{kind} {slug} does not exist"))?,
        field,
    ))
}

async fn save_list(
    api: &AcademyApi,
    kind: &str,
    slug: &str,
    field: &str,
    current: &[String],
    merged: &[String],
) -> anyhow::Result<()> {
    if current == merged {
        println!("  {kind} {slug}: already complete");
        return Ok(());
    }
    let path = format!("{kind}/{slug}");
    let (status, body) = api
        .learning(Method::PATCH, &path, Some(&json!({ (field): merged })))
        .await?;
    ensure!(status.is_success(), "{path}: {status} {body}");
    println!("  {kind} {slug}: now {} {field}", merged.len());
    Ok(())
}

fn strings(fields: &Map<String, Value>, name: &str) -> Vec<String> {
    let values = fields
        .get(name)
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    values
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    use axum::Router;
    use axum::extract::{Request, State};
    use axum::response::{IntoResponse, Response};
    use cyberdyne_adapters::settings::Settings;
    use cyberdyne_domain::learning::LEVELS;
    use cyberdyne_http::AppState;
    use cyberdyne_testkit::with_service;
    use uuid::Uuid;

    use super::*;

    type Calls = Arc<Mutex<Vec<(String, Value)>>>;

    /// Has one path (`a`, `b`) and one module (`x`); everything else can be created.
    async fn stub(State(calls): State<Calls>, request: Request) -> Response {
        let call = format!("{} {}", request.method(), request.uri().path());
        let call = call.replace("/api/v1/admin/learning/", "");
        let bytes = axum::body::to_bytes(request.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        let answer = match call.as_str() {
            "GET paths" => axum::Json(json!([{ "slug": "old", "moduleSlugs": ["a", "b"] }])),
            "GET modules" => axum::Json(json!([{ "slug": "m", "courseSlugs": ["x"] }])),
            "POST paths" if body["slug"] == "old" => return StatusCode::CONFLICT.into_response(),
            _ => axum::Json(Value::Null),
        };
        calls.lock().unwrap().push((call, body));
        answer.into_response()
    }

    async fn calls_of(track: &str) -> Vec<(String, Value)> {
        let calls = Calls::default();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let app = Router::new().fallback(stub).with_state(calls.clone());
        tokio::spawn(async move { axum::serve(listener, app).await });
        let file = std::env::temp_dir().join(format!("track-{}.toml", listener_name(&base)));
        std::fs::write(&file, track).unwrap();
        let api = AcademyApi::new(reqwest::Client::new(), base, "token".to_owned());
        apply(&api, &file).await.unwrap();
        std::fs::remove_file(file).unwrap();
        let calls = calls.lock().unwrap();
        calls
            .iter()
            .filter(|(call, _)| !call.starts_with("GET"))
            .cloned()
            .collect()
    }

    fn listener_name(base: &str) -> &str {
        base.rsplit(':').next().unwrap()
    }

    fn content(path: &str) -> PathBuf {
        let content = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content");
        content.join(path)
    }

    fn track(name: &str) -> Track {
        let text = std::fs::read_to_string(content(&format!("tracks/{name}.toml"))).unwrap();
        Track::parse(&text).unwrap()
    }

    /// Every built-in course.
    fn catalogue() -> Vec<String> {
        #[derive(Deserialize)]
        struct Courses {
            courses: Vec<String>,
        }
        let text = std::fs::read_to_string(content("courses.toml")).unwrap();
        toml::from_str::<Courses>(&text).unwrap().courses
    }

    fn slugs(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|entry| entry.slug.as_str()).collect()
    }

    fn bundled_courses(track: &Track) -> Vec<String> {
        let modules = track.modules.iter();
        modules
            .flat_map(|module| strings(&module.fields, "courseSlugs"))
            .collect()
    }

    #[test]
    fn every_track_file_is_valid() {
        let catalogue: HashSet<_> = catalogue().into_iter().collect();
        let mut modules = HashSet::new();
        let mut files = 0;
        for file in std::fs::read_dir(content("tracks")).unwrap() {
            let file = file.unwrap().path();
            let track = track(file.file_stem().unwrap().to_str().unwrap());
            let introduced = track.intro_courses.iter().map(|intro| intro.course.clone());
            for course in bundled_courses(&track).into_iter().chain(introduced) {
                assert!(catalogue.contains(&course), "{course} is not built in");
            }
            for module in track.modules {
                let level = module.fields["level"].as_str().unwrap_or_default();
                assert!(LEVELS.contains(&level), "{}: {level}", module.slug);
                assert!(
                    modules.insert(module.slug.clone()),
                    "{} is in two files",
                    module.slug
                );
            }
            files += 1;
        }
        assert!(files >= 17);
    }

    #[test]
    fn a_single_path_lists_the_modules_of_its_file_in_order() {
        for (path, modules) in [
            ("computer-engineering", 10),
            ("civil-engineering", 12),
            ("chemical-engineering", 13),
            ("geospatial-engineering", 13),
            ("environmental-engineering", 14),
        ] {
            let track = track(&format!("{path}-path"));
            assert_eq!(slugs(&track.paths), [path]);
            assert_eq!(track.modules.len(), modules, "{path}");
            let listed = strings(&track.paths[0].fields, "moduleSlugs");
            assert_eq!(listed, slugs(&track.modules));
        }
    }

    #[test]
    fn several_paths_share_out_all_modules_of_their_file() {
        let life = [
            "life-sciences-foundations",
            "bioinformatics-omics",
            "drug-design-ai",
        ];
        let mechanical = [
            "mechanical-foundations",
            "mechatronics-robotics",
            "generative-design-ai",
        ];
        for (file, paths, modules, courses) in [
            ("life-sciences-paths", life, 50, 150),
            ("mechanical-engineering-paths", mechanical, 27, 81),
        ] {
            let track = track(file);
            assert_eq!(slugs(&track.paths), paths);
            assert_eq!(track.modules.len(), modules);
            assert_eq!(bundled_courses(&track).len(), courses);
            let listed: HashSet<_> = track
                .paths
                .iter()
                .flat_map(|path| strings(&path.fields, "moduleSlugs"))
                .collect();
            assert_eq!(listed.len(), modules, "every module is in a path");
        }
    }

    #[test]
    fn additions_extend_computer_engineering_with_one_module() {
        for (file, module) in [
            ("add-startups-ai", "startups-in-the-age-of-ai"),
            ("add-selling-software", "selling-software-in-the-age-of-ai"),
            ("add-react-basics", "react-basics"),
            ("add-svelte-basics", "svelte-basics"),
            ("add-pytorch-basics", "pytorch-basics"),
            ("add-fine-tuning-llms", "fine-tuning-llms"),
            ("add-system-design-interview", "system-design-interview"),
            ("add-tensorflow-basics", "tensorflow-basics"),
            ("add-gpu-programming", "gpu-programming-cuda-opencl"),
        ] {
            let track = track(file);
            assert_eq!(track.extends.as_deref(), Some("computer-engineering"));
            assert_eq!(slugs(&track.modules), [module]);
        }
        let devops = track("add-devops-fundamentals-to-ce-devops");
        assert_eq!(devops.intro_courses[0].module, "ce-devops");
        assert_eq!(devops.intro_courses[0].course, "devops-fundamentals");
    }

    /// The real service on a port of its own, as an editor.
    async fn serve(state: AppState) -> AcademyApi {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let app = cyberdyne_http::router(state);
        tokio::spawn(async move { axum::serve(listener, app).await });
        AcademyApi::new(
            reqwest::Client::new(),
            base,
            format!("editor:{}", Uuid::nil()),
        )
    }

    async fn apply_file(api: &AcademyApi, name: &str) {
        let file = content(&format!("tracks/{name}.toml"));
        apply(api, &file).await.unwrap();
    }

    #[tokio::test]
    #[ignore = "needs TEST_DATABASE_URL"]
    async fn the_admin_api_accepts_paths_repeats_and_extensions() {
        with_service(|client, pool| async move {
            sqlx::query(
                "INSERT INTO courses (id, slug, title, description, level, status, mandatory,
                                      sort_order, created_at)
                 SELECT gen_random_uuid(), slug, slug, 'd', 'Beginner', 'published', false, 0,
                        now()
                 FROM unnest($1::text[]) slug",
            )
            .bind(catalogue())
            .execute(&pool)
            .await
            .unwrap();
            let settings = Settings::from_vars([]).unwrap();
            let api = serve(cyberdyne_testkit::state(settings, pool)).await;

            let path = "computer-engineering";
            let list = async || current_list(&api, "paths", path, "moduleSlugs").await;
            let read = async |what| client.get(&format!("/api/v1/learning/{what}")).await.bytes;
            apply_file(&api, "computer-engineering-path").await;
            let modules = list().await.unwrap();
            assert_eq!(modules, slugs(&track("computer-engineering-path").modules));

            let before = (read("paths?lang=es").await, read("modules?lang=es").await);
            apply_file(&api, "computer-engineering-path").await;
            let after = (read("paths?lang=es").await, read("modules?lang=es").await);
            assert!(before == after, "repeating changes nothing");

            for _ in 0..2 {
                apply_file(&api, "add-react-basics").await;
                let extended = list().await.unwrap();
                assert_eq!(extended[..modules.len()], modules);
                assert_eq!(extended[modules.len()..], ["react-basics"]);
            }
            let spanish = String::from_utf8(read("modules?lang=es").await).unwrap();
            let title = &track("add-react-basics").modules[0].translations["es"]["title"];
            assert!(spanish.contains(title.as_str().unwrap()));

            // An editor made this module; the file only puts a course first.
            let devops = json!({
                "slug": "ce-devops", "title": "DevOps", "category": "c", "description": "d",
                "level": "Beginner", "duration": "1h", "icon": "x",
                "courseSlugs": ["docker-basics"],
            });
            let (status, _) = api
                .learning(Method::POST, "modules", Some(&devops))
                .await
                .unwrap();
            assert_eq!(status, StatusCode::CREATED);
            for _ in 0..2 {
                apply_file(&api, "add-devops-fundamentals-to-ce-devops").await;
                let courses = current_list(&api, "modules", "ce-devops", "courseSlugs").await;
                assert_eq!(courses.unwrap(), ["devops-fundamentals", "docker-basics"]);
            }
        })
        .await;
    }

    #[test]
    fn a_path_may_only_use_modules_of_its_file() {
        let track = "[[paths]]\nslug = 'p'\nmoduleSlugs = ['ghost']";
        assert!(
            Track::parse(track)
                .unwrap_err()
                .to_string()
                .contains("ghost")
        );
    }

    #[tokio::test]
    async fn an_existing_path_gains_only_missing_modules() {
        let track = "[[paths]]\nslug = 'old'\nmoduleSlugs = ['b', 'c']\n
            [paths.translations.es]\ntitle = 'Viejo'\n
            [[modules]]\nslug = 'b'\ncourseSlugs = ['x']\n
            [[modules]]\nslug = 'c'\ncourseSlugs = ['y']";
        let calls = calls_of(track).await;
        let names: Vec<_> = calls.iter().map(|(call, _)| call.as_str()).collect();
        let expected = [
            "POST modules",
            "POST modules",
            "PATCH paths/old",
            "PUT paths/old/translations/es",
        ];
        assert_eq!(names, expected);
        assert_eq!(calls[0].1, json!({ "courseSlugs": ["x"], "slug": "b" }));
        assert_eq!(calls[2].1, json!({ "moduleSlugs": ["a", "b", "c"] }));
    }

    #[tokio::test]
    async fn a_file_can_extend_a_path_and_introduce_courses() {
        let track = "extends = 'old'\n[[modules]]\nslug = 'n'\ncourseSlugs = ['z']\n
            [[introCourses]]\nmodule = 'm'\ncourse = 'intro'\n
            [[introCourses]]\nmodule = 'm'\ncourse = 'x'";
        let calls = calls_of(track).await;
        assert_eq!(calls[1].1, json!({ "moduleSlugs": ["a", "b", "n"] }));
        assert_eq!(calls[2].1, json!({ "courseSlugs": ["intro", "x"] }));
        assert_eq!(calls.len(), 3, "a course already present changes nothing");
    }
}
