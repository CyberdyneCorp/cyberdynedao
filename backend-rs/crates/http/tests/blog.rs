#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use axum::http::{StatusCode, header};
use cyberdyne_testkit::{Client, Reply, with_service};
use serde_json::{Value, json};

const ADMIN: &str = "/api/v1/admin/blog/posts";
const PUBLIC: &str = "/api/v1/blog/posts";

async fn write(client: &Client, title: &str, more: Value) -> Reply {
    let mut body = json!({ "title": title, "bodyMd": "# Title\n\nFirst." });
    let extra = more.as_object().unwrap().clone();
    body.as_object_mut().unwrap().extend(extra);
    client.editor().post(ADMIN, body).await
}

async fn publish(client: &Client, slug: &str) -> Reply {
    client
        .editor()
        .post(&format!("{ADMIN}/{slug}/publish"), json!({}))
        .await
}

async fn browse(client: &Client, query: &str) -> (Vec<String>, i64) {
    let page = client.get(&format!("{PUBLIC}{query}")).await.json();
    let items = page["items"].as_array().unwrap();
    let slug = |item: &Value| item["slug"].as_str().unwrap().to_owned();
    (
        items.iter().map(slug).collect(),
        page["total"].as_i64().unwrap(),
    )
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn drafts_are_for_editors_until_published() {
    with_service(|client, _| async move {
        let created = write(&client, "Hello World", json!({ "tags": [" a "] })).await;
        assert_eq!(created.status, StatusCode::CREATED);
        let draft = created.json();
        assert_eq!(
            (&draft["status"], &draft["excerpt"]),
            (&json!("draft"), &json!("First."))
        );

        let path = format!("{PUBLIC}/hello-world");
        let hidden = client.get(&path).await;
        assert_eq!(hidden.status, StatusCode::NOT_FOUND);
        assert_eq!(hidden.json(), json!({ "detail": "post not found" }));
        assert_eq!(client.editor().get(&path).await.json(), draft);
        assert_eq!(browse(&client, "").await, (vec![], 0));
        assert_eq!(browse(&client.editor(), "").await.1, 1);
        let feed = client.get("/api/v1/blog/rss.xml").await;
        assert!(!String::from_utf8(feed.bytes).unwrap().contains("<item>"));

        let published = publish(&client, "hello-world").await;
        assert_eq!(published.json()["status"], "published");
        assert_eq!(client.get(&path).await.json(), published.json());
        assert_eq!(
            browse(&client, "").await,
            (vec!["hello-world".to_owned()], 1)
        );
        let feed = client.get("/api/v1/blog/rss.xml").await;
        assert_eq!(
            feed.headers[header::CONTENT_TYPE],
            "application/rss+xml; charset=utf-8"
        );
        let xml = String::from_utf8(feed.bytes).unwrap();
        assert!(xml.contains("/blog/hello-world</link>"), "{xml}");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn conflicts_and_unknown_posts() {
    with_service(|client, _| async move {
        write(&client, "Hello", json!({})).await;
        for (title, more) in [
            ("hello!", json!({})),
            // An unknown category has always been reported this way.
            (
                "Other",
                json!({ "slug": "hello2", "categorySlug": "ghost" }),
            ),
        ] {
            let conflict = write(&client, title, more).await;
            assert_eq!(conflict.status, StatusCode::CONFLICT);
        }
        assert_eq!(browse(&client.editor(), "").await.1, 1);
        publish(&client, "hello").await;
        let again = publish(&client, "hello").await;
        assert_eq!(again.status, StatusCode::CONFLICT);
        assert_eq!(
            again.json(),
            json!({ "detail": "already published: hello" })
        );
        assert_eq!(
            publish(&client, "ghost").await.status,
            StatusCode::NOT_FOUND
        );
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn lists_filter_and_page() {
    with_service(|client, pool| async move {
        sqlx::query("INSERT INTO blog_categories (slug, name) VALUES ('test-news', 'News')")
            .execute(&pool)
            .await
            .unwrap();
        write(&client, "one", json!({ "tags": ["x"] })).await;
        write(&client, "two", json!({ "categorySlug": "test-news" })).await;
        write(&client, "three", json!({})).await;
        publish(&client, "one").await;
        publish(&client, "two").await;
        let editor = client.editor();
        let owned = |slugs: &[&str]| slugs.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            browse(&editor, "").await,
            (owned(&["two", "one", "three"]), 3)
        );
        assert_eq!(
            browse(&client, "?category=test-news").await,
            (owned(&["two"]), 1)
        );
        assert_eq!(
            browse(&client, "?page=2&page_size=1").await,
            (owned(&["one"]), 2)
        );
        // Tags are matched within the page, so the total ignores them.
        assert_eq!(browse(&client, "?tag=x").await, (owned(&["one"]), 2));
        assert_eq!(browse(&client, "?tag=x&page_size=1").await, (vec![], 2));
        let odd = client
            .get(&format!("{PUBLIC}?page=0&page_size=10000"))
            .await
            .json();
        assert_eq!((&odd["page"], &odd["pageSize"]), (&json!(0), &json!(10000)));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn blank_posts_are_refused() {
    with_service(|client, _| async move {
        for (title, more, detail) in [
            ("  ", json!({}), "title cannot be empty"),
            (
                "Title",
                json!({ "bodyMd": "  " }),
                "body_md cannot be empty",
            ),
        ] {
            let refused = write(&client, title, more).await;
            assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(refused.json(), json!({ "detail": detail }));
        }
    })
    .await;
}
