#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use cyberdyne_application::blog;
use cyberdyne_domain::blog::{BlogError, BlogRepository, Post, PostDraft, PostFilter, PostStatus};

#[derive(Default)]
struct InMemory {
    posts: Mutex<Vec<Post>>,
    listed: Mutex<Option<PostFilter>>,
}

#[async_trait]
impl BlogRepository for InMemory {
    async fn create(&self, post: &Post) -> Result<(), BlogError> {
        self.posts.lock().unwrap().push(post.clone());
        Ok(())
    }

    async fn update(&self, post: &Post) -> Result<(), BlogError> {
        let mut posts = self.posts.lock().unwrap();
        *posts.iter_mut().find(|p| p.id == post.id).unwrap() = post.clone();
        Ok(())
    }

    async fn get(&self, slug: &str, include_drafts: bool) -> Result<Post, BlogError> {
        let posts = self.posts.lock().unwrap();
        let mut visible = posts
            .iter()
            .filter(|p| include_drafts || p.status == PostStatus::Published);
        let found = visible.find(|p| p.slug == slug).cloned();
        found.ok_or(BlogError::NotFound)
    }

    async fn list(&self, filter: PostFilter) -> Result<(Vec<Post>, i64), BlogError> {
        assert!(!filter.include_drafts, "drafts are never syndicated");
        *self.listed.lock().unwrap() = Some(filter);
        let posts = self.posts.lock().unwrap().clone();
        let total = posts.len() as i64;
        Ok((posts, total))
    }
}

fn draft(title: &str) -> PostDraft {
    PostDraft {
        title: title.to_owned(),
        body_md: "It's \"x\"".to_owned(),
        ..PostDraft::default()
    }
}

#[tokio::test]
async fn posts_are_created_as_drafts_then_published() {
    let repository = InMemory::default();
    let post = blog::create(&repository, draft("Hello")).await.unwrap();
    assert_eq!(
        (post.status, post.slug.as_str()),
        (PostStatus::Draft, "hello")
    );
    let published = blog::publish(&repository, "hello").await.unwrap();
    assert_eq!(published.status, PostStatus::Published);
    assert_eq!(repository.get("hello", false).await.unwrap(), published);
    let missing = blog::publish(&repository, "missing").await;
    assert!(matches!(missing, Err(BlogError::NotFound)));
}

#[tokio::test]
async fn listing_bounds_the_page() {
    let repository = InMemory::default();
    let filter = PostFilter {
        page: 0,
        page_size: 10_000,
        ..PostFilter::default()
    };
    blog::list(&repository, filter).await.unwrap();
    let used = repository.listed.lock().unwrap().take().unwrap();
    assert_eq!((used.page, used.page_size), (1, 100));
}

#[tokio::test]
async fn the_feed_escapes_what_authors_wrote() {
    let mut post = Post::new(draft("<unsafe & html>"), Utc::now()).unwrap();
    post.publish("2030-01-01T00:00:00.5Z".parse().unwrap())
        .unwrap();
    let id = post.id;
    let repository = InMemory::default();
    repository.create(&post).await.unwrap();
    let xml = blog::feed(&repository, "https://example.com/")
        .await
        .unwrap();
    let expected = format!(
        "<?xml version='1.0' encoding='UTF-8'?>
<rss version='2.0'>
<channel>
  <title>Cyberdyne Blog</title>
  <link>https://example.com/</link>
  <description>Latest from the Cyberdyne builder collective.</description>
  <lastBuildDate>2030-01-01T00:00:00.500000+00:00</lastBuildDate>
  <item>
    <title>&lt;unsafe &amp; html&gt;</title>
    <link>https://example.com/blog/unsafe-html</link>
    <guid>{id}</guid>
    <pubDate>2030-01-01T00:00:00.500000+00:00</pubDate>
    <description>It&apos;s &quot;x&quot;</description>
  </item>
</channel>
</rss>
"
    );
    assert_eq!(xml, expected);
}

#[tokio::test]
async fn an_empty_feed_has_no_items() {
    let xml = blog::feed(&InMemory::default(), "https://example.com")
        .await
        .unwrap();
    assert!(xml.contains("<lastBuildDate></lastBuildDate>"), "{xml}");
    assert!(!xml.contains("<item>"), "{xml}");
}
