#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use cyberdyne_adapters::settings::Settings;
use cyberdyne_adapters::storage::LocalFileStorage;
use cyberdyne_testkit::{Client, MemoryStorage, Reply, with_service, with_state};
use serde_json::Value;
use uuid::Uuid;

const EDITOR: &str = "/api/v1/admin/uploads";
const LEARNER: &str = "/api/v1/uploads";

struct File<'a>(&'a str, &'a str, &'a [u8]);

async fn send(client: &Client, path: &str, field: &str, files: &[File<'_>]) -> Reply {
    let mut body = Vec::new();
    for File(name, content_type, data) in files {
        let head = format!(
            "--XX\r\nContent-Disposition: form-data; name=\"{field}\"; filename=\"{name}\"\r\n\
             Content-Type: {content_type}\r\n\r\n"
        );
        body.extend_from_slice(head.as_bytes());
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(b"--XX--\r\n");
    let request = Request::post(path).header("content-type", "multipart/form-data; boundary=XX");
    client.send(request.body(Body::from(body)).unwrap()).await
}

fn learner(client: &Client) -> Client {
    client.with_token(format!("user:{}", Uuid::from_u128(3)))
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn uploaded_files_are_served_with_their_details() {
    let root = std::env::temp_dir().join(format!("uploads-{}", Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    let folder = root.to_str().unwrap().to_owned();
    with_state(
        |state| {
            let media_root = ("MEDIA_ROOT".to_owned(), folder.clone());
            state.settings = Arc::new(Settings::from_vars([media_root]).unwrap());
            state.storage = Arc::new(LocalFileStorage::new(folder));
        },
        |client, _| async move {
            let data = b"\x89PNG\r\npixels";
            let file = File("hero.png", "image/png; x=y", data);
            let stored = send(&client.editor(), EDITOR, "file", &[file]).await;
            assert_eq!(stored.status, StatusCode::CREATED);
            let stored = stored.json();
            assert_eq!(stored["category"], "image");
            assert_eq!(stored["contentType"], "image/png");
            assert_eq!(stored["originalFilename"], "hero.png");
            let url = stored["url"].as_str().unwrap();
            assert!(url.starts_with("/media/image/") && url.ends_with(".png"));

            let served = client.get(url).await;
            assert_eq!(served.status, StatusCode::OK);
            assert_eq!(served.headers["content-type"], "image/png");
            assert_eq!(served.bytes, data);
            let details = format!("{LEARNER}/{}", stored["id"].as_str().unwrap());
            assert_eq!(client.get(&details).await.json(), stored);
        },
    )
    .await;
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn learners_upload_attachments() {
    with_service(|client, _| async move {
        for (file, category) in [
            (File("diagram.png", "image/png", b"x"), "image"),
            (File("rows.csv", "text/csv", b"a,b\n1,2\n"), "document"),
        ] {
            let stored = send(&learner(&client), LEARNER, "file", &[file]).await;
            assert_eq!(stored.status, StatusCode::CREATED);
            let stored = stored.json();
            assert_eq!(stored["category"], category);
            assert_eq!(stored["status"], "stored");
            assert_eq!(stored["uploadedBy"], Uuid::from_u128(3).to_string());
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn names_cannot_carry_a_path() {
    with_service(|client, _| async move {
        let file = File("../../../../etc/passwd.png", "image/png", b"x");
        let stored = send(&client.editor(), EDITOR, "file", &[file]).await.json();
        assert_eq!(stored["originalFilename"], "passwd.png");
        let name = stored["storedFilename"].as_str().unwrap();
        assert!(Uuid::parse_str(name.strip_suffix(".png").unwrap()).is_ok());
    })
    .await;
}

/// One refused file refuses the batch, and leaves nothing behind.
#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn batches_are_stored_whole_or_not_at_all() {
    let storage = Arc::new(MemoryStorage::default());
    let files = storage.clone();
    with_state(
        |state| state.storage = storage,
        |client, pool| async move {
            let path = format!("{EDITOR}/batch");
            let image = || File("a.png", "image/png", b"a");
            let program = File("evil.exe", "application/x-msdownload", b"MZ");
            let refused = send(&client.editor(), &path, "files", &[image(), program]).await;
            assert_eq!(refused.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
            assert!(files.0.lock().unwrap().is_empty());
            let count = sqlx::query_scalar("SELECT count(*) FROM uploads");
            let count: i64 = count.fetch_one(&pool).await.unwrap();
            assert_eq!(count, 0);

            let document = File("d.pdf", "application/pdf", b"%PDF-1.4");
            let stored = send(&client.editor(), &path, "files", &[image(), document]).await;
            assert_eq!(stored.status, StatusCode::CREATED);
            let stored = stored.json();
            let categories = stored["items"].as_array().unwrap().iter();
            let categories: Vec<&Value> = categories.map(|item| &item["category"]).collect();
            assert_eq!(categories, ["image", "document"]);
            assert_eq!(files.0.lock().unwrap().len(), 2);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn refused_uploads() {
    with_service(|client, _| async move {
        let image = || File("a.png", "image/png", b"a");
        let editor = client.editor();
        for path in [EDITOR, LEARNER] {
            let program = File("evil.exe", "application/x-msdownload", b"MZ");
            let refused = send(&editor, path, "file", &[program]).await;
            assert_eq!(refused.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
            let anonymous = send(&client, path, "file", &[image()]).await;
            assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
        }
        let large = vec![0; 11 * 1024 * 1024];
        let large = File("big.png", "image/png", &large);
        let refused = send(&editor, EDITOR, "file", &[large]).await;
        assert_eq!(refused.status, StatusCode::PAYLOAD_TOO_LARGE);
        let forbidden = send(&learner(&client), EDITOR, "file", &[image()]).await;
        assert_eq!(forbidden.status, StatusCode::FORBIDDEN);
        let unknown = client.get(&format!("{LEARNER}/{}", Uuid::new_v4())).await;
        assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    })
    .await;
}
