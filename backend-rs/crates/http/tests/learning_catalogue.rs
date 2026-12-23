//! Authoring modules and paths, their translations, and what the public sees of them.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};

const MODULES: &str = "/api/v1/admin/learning/modules";
const PATHS: &str = "/api/v1/admin/learning/paths";

fn module(slug: &str) -> Value {
    json!({
        "slug": slug, "title": "Digital Logic", "category": "Engineering",
        "description": "Gates and circuits.", "level": "Beginner", "duration": "3 courses",
        "icon": "🔢", "topics": ["Gates"],
    })
}

fn path(slug: &str, modules: &[&str]) -> Value {
    json!({
        "slug": slug, "title": "Computer Engineering", "description": "The stack.",
        "moduleSlugs": modules, "estimatedTime": "24 weeks", "icon": "🖥️",
    })
}

async fn create(editor: &Client, to: &str, body: Value) {
    let reply = editor.post(to, body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.json());
}

/// The entry of a list, or null.
async fn find(client: &Client, list: &str, slug: &str) -> Value {
    let entries = client.get(list).await.json();
    let mut entries = entries.as_array().unwrap().iter();
    let found = entries.find(|entry| entry["slug"] == slug);
    found.cloned().unwrap_or_default()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn starts_with_the_built_in_catalogue() {
    with_service(|client, _| async move {
        let modules = client.get("/api/v1/learning/modules").await.json();
        let paths = client.get("/api/v1/learning/paths").await.json();
        assert_eq!(modules.as_array().unwrap().len(), 12);
        assert_eq!(paths.as_array().unwrap().len(), 5);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_created_module_is_public_and_last() {
    with_service(|client, _| async move {
        let editor = client.editor();
        let mut body = module("");
        body.as_object_mut().unwrap().remove("slug");
        create(&editor, MODULES, body.clone()).await;

        let list = client.get("/api/v1/learning/modules").await.json();
        let last = list.as_array().unwrap().last().unwrap().clone();
        assert_eq!(last["slug"], "digital-logic");
        assert_eq!(last["topics"], json!(["Gates"]));
        assert_eq!(
            (&last["courseSlugs"], &last["courses"]),
            (&json!([]), &json!([]))
        );

        let again = editor.post(MODULES, body).await;
        assert_eq!(again.status, StatusCode::CONFLICT);
        assert_eq!(
            again.json()["detail"],
            "learning module 'digital-logic' already exists"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn modules_are_updated_field_by_field_and_deleted() {
    with_service(|client, _| async move {
        let editor = client.editor();
        create(&editor, MODULES, module("m1")).await;
        let m1 = format!("{MODULES}/m1");
        let changed = editor
            .patch(
                &m1,
                json!({ "title": "M1 v2", "topics": [], "level": null }),
            )
            .await;
        assert_eq!(changed.status, StatusCode::OK);
        let changed = changed.json();
        assert_eq!(changed["title"], "M1 v2");
        assert_eq!(changed["topics"], json!([]));
        assert_eq!(changed["level"], "Beginner", "null changes nothing");
        assert_eq!(
            find(&client, "/api/v1/learning/modules", "m1").await,
            changed
        );

        assert_eq!(editor.delete(&m1).await.status, StatusCode::NO_CONTENT);
        let gone = editor.patch(&m1, json!({ "title": "x" })).await;
        assert_eq!(gone.status, StatusCode::NOT_FOUND);
        assert_eq!(gone.json()["detail"], "no learning module with slug='m1'");
        assert_eq!(editor.delete(&m1).await.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn unknown_levels_are_refused() {
    with_service(|client, _| async move {
        let editor = client.editor();
        let mut body = module("m1");
        body["level"] = "Expert".into();
        let refused = editor.post(MODULES, body).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        let list = "/api/v1/learning/modules";
        assert_eq!(find(&client, list, "m1").await, Value::Null);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn paths_use_existing_modules_only() {
    with_service(|client, _| async move {
        let editor = client.editor();
        create(&editor, MODULES, module("m1")).await;
        create(&editor, MODULES, module("m2")).await;
        let refused = editor.post(PATHS, path("p", &["m1", "ghost"])).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            refused.json()["detail"],
            "path references unknown module slug(s): ghost"
        );
        let list = "/api/v1/learning/paths";
        assert_eq!(find(&client, list, "p").await, Value::Null, "nothing saved");

        create(&editor, PATHS, path("p", &["m1", "m2"])).await;
        let public = find(&client, list, "p").await;
        assert_eq!(public["moduleSlugs"], json!(["m1", "m2"]));
        assert_eq!(public["estimatedTime"], "24 weeks");
        let again = editor.post(PATHS, path("p", &[])).await;
        assert_eq!(again.status, StatusCode::CONFLICT);
        let changed = editor
            .patch(&format!("{PATHS}/p"), json!({ "icon": "x" }))
            .await
            .json();
        assert_eq!(changed["icon"], "x");
        assert_eq!(changed["moduleSlugs"], json!(["m1", "m2"]));
        let deleted = editor.delete(&format!("{PATHS}/p")).await;
        assert_eq!(deleted.status, StatusCode::NO_CONTENT);
        assert_eq!(find(&client, list, "p").await, Value::Null);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn unknown_paths_cannot_be_changed() {
    with_service(|client, _| async move {
        let editor = client.editor();
        let ghost = format!("{PATHS}/ghost");
        let order = json!({ "moduleSlugs": [] });
        for reply in [
            editor.patch(&ghost, json!({ "title": "x" })).await,
            editor.delete(&ghost).await,
            editor
                .post(&format!("{ghost}/modules/reorder"), order)
                .await,
            editor.get(&format!("{ghost}/translations")).await,
        ] {
            assert_eq!(reply.status, StatusCode::NOT_FOUND);
            assert_eq!(reply.json()["detail"], "no learning path with slug='ghost'");
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn authoring_requires_an_editor() {
    with_service(|client, _| async move {
        let learner = client.with_token(format!("user:{}", uuid::Uuid::from_u128(2)));
        for (caller, expected) in [
            (&client, StatusCode::UNAUTHORIZED),
            (&learner, StatusCode::FORBIDDEN),
            (&client.with_token("service:bot"), StatusCode::FORBIDDEN),
        ] {
            // Before the input is looked at.
            for reply in [
                caller.get(MODULES).await,
                caller.get(PATHS).await,
                caller.post(MODULES, json!({})).await,
                caller.post(PATHS, json!({})).await,
                caller.patch(&format!("{MODULES}/x"), json!({})).await,
                caller.patch(&format!("{PATHS}/x"), json!({})).await,
                caller.delete(&format!("{MODULES}/x")).await,
                caller.delete(&format!("{PATHS}/x")).await,
                caller
                    .post(&format!("{PATHS}/x/modules/reorder"), json!({}))
                    .await,
                caller.get(&format!("{MODULES}/x/translations")).await,
                caller
                    .put(&format!("{PATHS}/x/translations/es"), json!({}))
                    .await,
                caller.delete(&format!("{PATHS}/x/translations/es")).await,
            ] {
                assert_eq!(reply.status, expected);
            }
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn modules_show_published_courses_only() {
    with_service(|client, _| async move {
        let editor = client.editor();
        let courses = "/api/v1/admin/courses";
        let course = json!({ "title": "Linkable", "description": "d", "level": "Beginner" });
        create(&editor, courses, course).await;
        let mut stage = module("stage");
        stage["courseSlugs"] = json!(["linkable"]);

        let draft = editor.post(MODULES, stage.clone()).await;
        assert_eq!(draft.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            draft.json()["detail"],
            "module references unknown course slug(s): linkable"
        );

        editor
            .post(&format!("{courses}/linkable/publish"), json!({}))
            .await;
        let created = editor.post(MODULES, stage).await.json();
        assert_eq!(created["courseSlugs"], json!(["linkable"]));
        assert_eq!(created["courses"], json!([]), "only lists resolve them");
        let card = json!([{ "slug": "linkable", "title": "Linkable", "level": "Beginner" }]);
        let public = "/api/v1/learning/modules";
        assert_eq!(find(&client, public, "stage").await["courses"], card);
        assert_eq!(find(&editor, MODULES, "stage").await["courses"], card);

        // A course withdrawn later stays linked but is not shown, not even to editors.
        editor
            .post(&format!("{courses}/linkable/unpublish"), json!({}))
            .await;
        let withdrawn = find(&editor, MODULES, "stage").await;
        assert_eq!(withdrawn["courseSlugs"], json!(["linkable"]));
        assert_eq!(withdrawn["courses"], json!([]));

        let unknown = json!({ "courseSlugs": ["nope"] });
        let refused = editor.patch(&format!("{MODULES}/stage"), unknown).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn course_titles_follow_the_language() {
    with_service(|client, pool| async move {
        let editor = client.editor();
        let courses = "/api/v1/admin/courses";
        let course = json!({ "title": "Linkable", "description": "d", "level": "Beginner" });
        create(&editor, courses, course).await;
        editor
            .post(&format!("{courses}/linkable/publish"), json!({}))
            .await;
        sqlx::query(
            "INSERT INTO course_translations (id, course_id, language, title, description,
                                              source_hash)
             SELECT gen_random_uuid(), id, 'es', 'Enlazable', '', '' FROM courses",
        )
        .execute(&pool)
        .await
        .unwrap();
        let mut stage = module("stage");
        stage["courseSlugs"] = json!(["linkable"]);
        create(&editor, MODULES, stage).await;

        for (list, title) in [
            ("/api/v1/learning/modules?lang=es", "Enlazable"),
            ("/api/v1/learning/modules?lang=fr", "Linkable"),
            ("/api/v1/learning/modules", "Linkable"),
        ] {
            let stage = find(&client, list, "stage").await;
            assert_eq!(stage["courses"][0]["title"], title, "{list}");
        }
        let admin = format!("{MODULES}?lang=es");
        let stage = find(&editor, &admin, "stage").await;
        assert_eq!(
            stage["courses"][0]["title"], "Linkable",
            "editors see English"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn module_translations_fall_back_to_english_field_by_field() {
    with_service(|client, _| async move {
        let editor = client.editor();
        create(&editor, MODULES, module("m1")).await;
        let translations = format!("{MODULES}/m1/translations");
        let spanish = format!("{translations}/es");
        let saved = editor
            .put(&spanish, json!({ "title": "Lógica Digital" }))
            .await;
        assert_eq!(saved.status, StatusCode::OK);
        let expected = json!({ "language": "es", "title": "Lógica Digital", "description": "" });
        assert_eq!(saved.json(), expected);
        assert_eq!(editor.get(&translations).await.json(), json!([expected]));

        let list = "/api/v1/learning/modules";
        let translated = find(&client, &format!("{list}?lang=es"), "m1").await;
        assert_eq!(translated["title"], "Lógica Digital");
        assert_eq!(translated["description"], "Gates and circuits.");
        let request = Request::get(list).header("accept-language", "es-MX");
        let reply = client.send(request.body(Body::empty()).unwrap()).await;
        assert!(String::from_utf8(reply.bytes).unwrap().contains("Lógica"));
        for english in [list.to_owned(), format!("{list}?lang=fr")] {
            assert_eq!(
                find(&client, &english, "m1").await["title"],
                "Digital Logic"
            );
        }

        let changed = json!({ "title": "Lógica", "description": "Puertas." });
        editor.put(&spanish, changed.clone()).await;
        editor.put(&format!("{translations}/pt-BR"), changed).await;
        let saved = editor.get(&translations).await.json();
        assert_eq!(saved[0]["title"], "Lógica", "replaced, not added");
        assert_eq!(saved[1]["language"], "pt-BR");
        assert_eq!(saved.as_array().unwrap().len(), 2);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn path_translations_can_be_deleted() {
    with_service(|client, _| async move {
        let editor = client.editor();
        create(&editor, PATHS, path("p", &[])).await;
        let portuguese = format!("{PATHS}/p/translations/pt-BR");
        let text = json!({ "title": "Engenharia", "description": "A pilha." });
        editor.put(&portuguese, text).await;
        let list = "/api/v1/learning/paths?lang=pt-BR";
        let translated = find(&client, list, "p").await;
        assert_eq!(translated["title"], "Engenharia");
        assert_eq!(translated["description"], "A pilha.");

        let deleted = editor.delete(&portuguese).await;
        assert_eq!(deleted.status, StatusCode::NO_CONTENT);
        assert_eq!(
            find(&client, list, "p").await["title"],
            "Computer Engineering"
        );
        let again = editor.delete(&portuguese).await;
        assert_eq!(again.status, StatusCode::NOT_FOUND);
        assert_eq!(
            again.json()["detail"],
            "no 'pt-BR' translation for path 'p'"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn translations_need_a_supported_language_and_an_existing_entry() {
    with_service(|client, _| async move {
        let editor = client.editor();
        create(&editor, MODULES, module("m1")).await;
        let text = json!({ "title": "x" });
        for language in ["en", "de"] {
            let to = format!("{MODULES}/m1/translations/{language}");
            for refused in [
                editor.put(&to, text.clone()).await,
                editor.delete(&to).await,
            ] {
                assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
            }
        }
        let ghost = format!("{MODULES}/ghost/translations/es");
        let missing = editor.put(&ghost, text).await;
        assert_eq!(missing.status, StatusCode::NOT_FOUND);
        assert_eq!(
            missing.json()["detail"],
            "no learning module with slug='ghost'"
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn public_lists_can_be_revalidated() {
    with_service(|client, _| async move {
        for list in ["/api/v1/learning/modules", "/api/v1/learning/paths"] {
            let first = client.get(list).await;
            let request = Request::get(list).header("if-none-match", &first.headers["etag"]);
            let second = client.send(request.body(Body::empty()).unwrap()).await;
            assert_eq!(second.status, StatusCode::NOT_MODIFIED);
        }
    })
    .await;
}
