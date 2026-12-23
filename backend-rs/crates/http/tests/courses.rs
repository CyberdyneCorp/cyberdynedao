#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use cyberdyne_testkit::{Client, with_service};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const COURSES: &str = "/api/v1/courses";
const ADMIN: &str = "/api/v1/admin/courses";

fn user(client: &Client) -> Client {
    client.with_token(format!("user:{}", Uuid::from_u128(2)))
}

async fn create(client: &Client, title: &str, level: &str) -> Value {
    let body = json!({ "title": title, "description": "d", "level": level });
    let created = client.editor().post(ADMIN, body).await;
    assert_eq!(created.status, StatusCode::CREATED);
    created.json()
}

async fn add_text(client: &Client, slug: &str, title: &str, body: &str, position: i32) -> Value {
    let lesson = json!({
        "title": title, "lessonType": "text", "textBody": body, "sortOrder": position,
    });
    let path = format!("{ADMIN}/{slug}/lessons");
    let created = client.editor().post(&path, lesson).await;
    assert_eq!(created.status, StatusCode::CREATED);
    created.json()
}

async fn publish(client: &Client, slug: &str) {
    let path = format!("{ADMIN}/{slug}/publish");
    let published = client.editor().post(&path, json!({})).await;
    assert_eq!(published.status, StatusCode::OK);
    assert_eq!(published.json()["status"], "published");
}

async fn slugs(client: &Client, query: &str) -> Vec<String> {
    let listed = client.get(&format!("{COURSES}{query}")).await.json();
    let slug = |course: &Value| course["slug"].as_str().unwrap().to_owned();
    listed.as_array().unwrap().iter().map(slug).collect()
}

fn titles(course: &Value) -> Vec<&str> {
    let lessons = course["lessons"].as_array().unwrap();
    lessons
        .iter()
        .map(|l| l["title"].as_str().unwrap())
        .collect()
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn courses_are_public_once_published() {
    with_service(|client, _| async move {
        let created = create(&client, "Solidity 101", "Beginner").await;
        assert_eq!(created["slug"], "solidity-101");
        assert_eq!(created["status"], "draft");
        assert_eq!(created["lessonCount"], 0);
        assert!(slugs(&client, "").await.is_empty());

        add_text(&client, "solidity-101", "Intro", "# Hello", 0).await;
        publish(&client, "solidity-101").await;
        assert_eq!(slugs(&client, "").await, ["solidity-101"]);
        let detail = client.get("/api/v1/courses/solidity-101").await.json();
        assert_eq!(detail["lessonCount"], 1);
        assert_eq!(titles(&detail), ["Intro"]);

        let path = format!("{ADMIN}/solidity-101/unpublish");
        client.editor().post(&path, json!({})).await;
        assert!(slugs(&client, "").await.is_empty());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn only_authors_see_drafts() {
    with_service(|client, _| async move {
        create(&client, "Draft", "Beginner").await;
        let id = Uuid::from_u128(2);
        let callers = [
            (client.with_token(format!("editor:{id}")), true),
            (client.with_token(format!("admin:{id}")), true),
            (client.with_token(format!("user:{id}")), false),
            (client.with_token("service:cyb_x"), false),
            (client.clone(), false),
        ];
        for (caller, sees_drafts) in callers {
            assert_eq!(slugs(&caller, "").await.len(), usize::from(sees_drafts));
            let expected = if sees_drafts {
                StatusCode::OK
            } else {
                StatusCode::NOT_FOUND
            };
            let read = caller.get("/api/v1/courses/draft").await;
            assert_eq!(read.status, expected);
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_catalogue_is_filtered_and_paged() {
    with_service(|client, _| async move {
        for (title, level) in [("C", "Beginner"), ("A", "Beginner"), ("B", "Advanced")] {
            let slug = create(&client, title, level).await["slug"].clone();
            publish(&client, slug.as_str().unwrap()).await;
        }
        assert_eq!(slugs(&client, "").await, ["b", "a", "c"]);
        assert_eq!(slugs(&client, "?level=Beginner").await, ["a", "c"]);
        assert_eq!(slugs(&client, "?limit=2").await, ["b", "a"]);
        assert_eq!(slugs(&client, "?limit=2&offset=2").await, ["c"]);
        for query in ["limit=0", "limit=201", "offset=-1", "level=Expert"] {
            let refused = client.get(&format!("{COURSES}?{query}")).await;
            assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY, "{query}");
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_catalogue_revalidates_with_its_etag() {
    with_service(|client, _| async move {
        create(&client, "X", "Beginner").await;
        publish(&client, "x").await;
        let first = client.get(COURSES).await;
        let etag = first.headers["etag"].clone();
        let again = || {
            let request = Request::get(COURSES).header("if-none-match", etag.clone());
            client.send(request.body(Body::empty()).unwrap())
        };
        assert_eq!(again().await.status, StatusCode::NOT_MODIFIED);
        create(&client, "Y", "Beginner").await;
        publish(&client, "y").await;
        assert_eq!(again().await.status, StatusCode::OK);
    })
    .await;
}

/// The withheld content must not leave the service at all.
#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn guests_read_only_the_first_lesson() {
    with_service(|client, _| async move {
        create(&client, "Gated", "Beginner").await;
        add_text(&client, "gated", "Two", "# second", 1).await;
        add_text(&client, "gated", "One", "# first", 0).await;
        let video = json!({
            "title": "Watch", "lessonType": "video", "contentUrl": "https://v/abc",
            "duration": "5 min", "sortOrder": 2,
        });
        client
            .editor()
            .post(&format!("{ADMIN}/gated/lessons"), video)
            .await;
        publish(&client, "gated").await;

        let guest = client.get("/api/v1/courses/gated").await.json();
        assert_eq!(titles(&guest), ["One", "Two", "Watch"]);
        assert_eq!(guest["lessons"][0]["textBody"], "# first");
        assert_eq!(guest["lessons"][1]["textBody"], Value::Null);
        assert_eq!(guest["lessons"][2]["contentUrl"], Value::Null);
        assert_eq!(guest["lessons"][2]["duration"], "5 min");

        let member = user(&client).get("/api/v1/courses/gated").await.json();
        assert_eq!(member["lessons"][1]["textBody"], "# second");
        assert_eq!(member["lessons"][2]["contentUrl"], "https://v/abc");
    })
    .await;
}

/// Which courses are mandatory, and by when, is not for the public.
#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn guests_do_not_see_policy() {
    with_service(|client, _| async move {
        create(&client, "Safety", "Beginner").await;
        publish(&client, "safety").await;
        let editor = client.editor();
        let mandatory = json!({ "mandatory": true });
        editor.patch(&format!("{ADMIN}/safety"), mandatory).await;
        let due = json!({ "dueAt": "2999-01-01T00:00:00Z" });
        editor.put(&format!("{ADMIN}/safety/deadline"), due).await;

        let read = async |caller: &Client| {
            let summary = caller.get(COURSES).await.json()[0].clone();
            let detail = caller.get("/api/v1/courses/safety").await.json();
            [summary, detail]
        };
        for course in read(&client).await {
            assert_eq!(course["mandatory"], false);
            assert_eq!(course["dueAt"], Value::Null);
            assert_eq!(course["deadlineStatus"], "none");
            assert_eq!(course["daysRemaining"], Value::Null);
        }
        for course in read(&user(&client)).await {
            assert_eq!(course["mandatory"], true);
            assert_eq!(course["dueAt"], "2999-01-01T00:00:00Z");
            assert_eq!(course["deadlineStatus"], "upcoming");
            assert!(course["daysRemaining"].as_i64().unwrap() > 0);
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn deadlines_are_set_and_cleared() {
    with_service(|client, _| async move {
        create(&client, "X", "Beginner").await;
        let (editor, path) = (client.editor(), format!("{ADMIN}/x/deadline"));
        let past = editor
            .put(&path, json!({ "dueAt": "2020-01-01T00:00:00Z" }))
            .await;
        assert_eq!(past.json()["deadlineStatus"], "overdue");
        let cleared = editor.put(&path, json!({ "dueAt": null })).await.json();
        assert_eq!(cleared["dueAt"], Value::Null);
        assert_eq!(cleared["deadlineStatus"], "none");
        let unknown = editor
            .put(&format!("{ADMIN}/ghost/deadline"), json!({ "dueAt": null }))
            .await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn courses_are_changed_reordered_and_deleted() {
    with_service(|client, _| async move {
        let editor = client.editor();
        for title in ["A", "B"] {
            create(&client, title, "Beginner").await;
        }
        let renamed = editor
            .patch(&format!("{ADMIN}/a"), json!({ "title": "Zed" }))
            .await
            .json();
        assert_eq!(
            (&renamed["title"], &renamed["slug"]),
            (&json!("Zed"), &json!("a"))
        );
        assert_eq!(renamed["description"], "d");

        let order = json!({ "order": { "b": 0, "a": 1 } });
        let reordered = editor.post(&format!("{ADMIN}/reorder"), order).await;
        assert_eq!(reordered.status, StatusCode::OK);
        assert_eq!(slugs(&editor, "").await, ["b", "a"]);

        let path = format!("{ADMIN}/a");
        assert_eq!(editor.delete(&path).await.status, StatusCode::NO_CONTENT);
        assert_eq!(editor.delete(&path).await.status, StatusCode::NOT_FOUND);
        assert_eq!(slugs(&editor, "").await, ["b"]);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn lessons_are_changed_reordered_and_deleted() {
    with_service(|client, _| async move {
        let editor = client.editor();
        create(&client, "X", "Beginner").await;
        let one = add_text(&client, "x", "One", "1", 0).await["id"].clone();
        let two = add_text(&client, "x", "Two", "2", 1).await["id"].clone();
        let path = format!("{ADMIN}/x/lessons/{}", one.as_str().unwrap());

        let changed = editor
            .patch(&path, json!({ "textBody": "new" }))
            .await
            .json();
        assert_eq!(
            (&changed["textBody"], &changed["title"]),
            (&json!("new"), &json!("One"))
        );

        let order = json!({ "order": { two.as_str().unwrap(): 0, one.as_str().unwrap(): 1 } });
        let reordered = editor
            .post(&format!("{ADMIN}/x/lessons/reorder"), order)
            .await;
        assert_eq!(titles(&reordered.json()), ["Two", "One"]);
        let read = editor.get("/api/v1/courses/x").await.json();
        assert_eq!(titles(&read), ["Two", "One"]);

        assert_eq!(editor.delete(&path).await.status, StatusCode::NO_CONTENT);
        assert_eq!(editor.delete(&path).await.status, StatusCode::NOT_FOUND);
        let gone = editor.patch(&path, json!({ "title": "x" })).await;
        assert_eq!(gone.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn refused_authoring() {
    with_service(|client, _| async move {
        create(&client, "X", "Beginner").await;
        let editor = client.editor();
        let course = json!({ "title": "X", "description": "d", "level": "Beginner" });
        let bare = json!({ "title": "L", "lessonType": "text" });
        let lessons = format!("{ADMIN}/x/lessons");
        for (path, body, status) in [
            (ADMIN, &course, StatusCode::CONFLICT),
            (&lessons, &bare, StatusCode::UNPROCESSABLE_ENTITY),
            (
                "/api/v1/admin/courses/ghost/publish",
                &course,
                StatusCode::NOT_FOUND,
            ),
            (
                "/api/v1/admin/courses/ghost/lessons",
                &bare,
                StatusCode::NOT_FOUND,
            ),
        ] {
            assert_eq!(
                editor.post(path, body.clone()).await.status,
                status,
                "{path}"
            );
        }
        let anonymous = client.post(ADMIN, course.clone()).await;
        assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
        let learner = user(&client).post(ADMIN, course).await;
        assert_eq!(learner.status, StatusCode::FORBIDDEN);
        let unknown = client.get("/api/v1/courses/ghost").await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn json_sent_without_its_content_type_is_refused() {
    with_service(|client, _| async move {
        let body = r#"{"title": "X", "description": "d", "level": "Beginner"}"#;
        let send = |request: axum::http::request::Builder| {
            let client = client.editor();
            async move { client.send(request.body(Body::from(body)).unwrap()).await }
        };
        let refused = send(Request::post(ADMIN)).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(refused.json()["detail"][0]["type"], "model_attributes_type");
        let typed = Request::post(ADMIN).header("content-type", "application/json");
        assert_eq!(send(typed).await.status, StatusCode::CREATED);
    })
    .await;
}

async fn translate(pool: &PgPool, table: &str, owner: &str, row: (&Value, &str, Option<&str>)) {
    let (id, title, text) = row;
    let column = if table == "course_translations" {
        "description"
    } else {
        "text_body"
    };
    sqlx::query(&format!(
        "INSERT INTO {table} (id, {owner}, language, title, {column}, source_hash) \
         VALUES (gen_random_uuid(), $1::uuid, 'pt-BR', $2, $3, 'h')"
    ))
    .bind(id.as_str().unwrap())
    .bind(title)
    .bind(text)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn translations_replace_the_text_field_by_field() {
    with_service(|client, pool| async move {
        let course = create(&client, "Calculus", "Beginner").await;
        let limits = add_text(&client, "calculus", "Limits", "# Limits", 0).await;
        add_text(&client, "calculus", "Series", "# Series", 1).await;
        publish(&client, "calculus").await;
        // Longer than the 256 characters an English title may have.
        let long = "Limites ".repeat(80);
        let row = (&course["id"], "Cálculo", Some(""));
        translate(&pool, "course_translations", "course_id", row).await;
        let row = (&limits["id"], long.as_str(), Some("# Limites"));
        translate(&pool, "lesson_translations", "lesson_id", row).await;

        let path = "/api/v1/courses/calculus";
        let header = Request::get(path).header("accept-language", "pt-BR,en;q=0.5");
        let header = client
            .send(header.body(Body::empty()).unwrap())
            .await
            .json();
        let query = client.get(&format!("{path}?lang=pt-BR")).await.json();
        assert_eq!(header, query);
        assert_eq!(query["title"], "Cálculo");
        assert_eq!(
            query["description"], "d",
            "blank translations fall back to English"
        );
        assert_eq!(titles(&query), [long.as_str(), "Series"]);
        assert_eq!(query["lessons"][0]["textBody"], "# Limites");
        let listed = client.get(&format!("{COURSES}?lang=pt-BR")).await.json();
        assert_eq!(listed[0]["title"], "Cálculo");

        for query in ["", "?lang=fr", "?lang=xx"] {
            let english = client.get(&format!("{path}{query}")).await.json();
            assert_eq!(english["title"], "Calculus", "{query}");
            assert_eq!(titles(&english), ["Limits", "Series"]);
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn blank_titles_are_refused() {
    with_service(|client, _| async move {
        create(&client, "Course", "Beginner").await;
        let lesson = add_text(&client, "course", "Lesson", "text", 0).await;
        let editor = client.editor();
        let (course, lessons) = (format!("{ADMIN}/course"), format!("{ADMIN}/course/lessons"));
        let lesson = format!("{lessons}/{}", lesson["id"].as_str().unwrap());
        let untitled = json!({ "title": "  " });
        let new_course = json!({ "title": "  ", "level": "Beginner" });
        let new_lesson = json!({ "title": "  ", "lessonType": "text", "textBody": "b" });
        for refused in [
            editor.post(ADMIN, new_course).await,
            editor.patch(&course, untitled.clone()).await,
            editor.post(&lessons, new_lesson).await,
            editor.patch(&lesson, untitled).await,
        ] {
            assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(refused.json(), json!({ "detail": "title cannot be empty" }));
        }
    })
    .await;
}
