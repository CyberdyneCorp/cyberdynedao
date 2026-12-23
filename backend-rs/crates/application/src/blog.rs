//! Reading, authoring and syndicating blog posts.

use chrono::{DateTime, SecondsFormat, Timelike, Utc};
use cyberdyne_domain::blog::{BlogError, BlogRepository, Post, PostDraft, PostFilter};

const MAX_PAGE_SIZE: i64 = 100;
const FEED_LENGTH: i64 = 50;

pub async fn list(
    repository: &dyn BlogRepository,
    filter: PostFilter,
) -> Result<(Vec<Post>, i64), BlogError> {
    let filter = PostFilter {
        page: filter.page.max(1),
        page_size: filter.page_size.clamp(1, MAX_PAGE_SIZE),
        ..filter
    };
    repository.list(filter).await
}

pub async fn create(repository: &dyn BlogRepository, draft: PostDraft) -> Result<Post, BlogError> {
    let post = Post::new(draft, Utc::now())?;
    repository.create(&post).await?;
    Ok(post)
}

pub async fn publish(repository: &dyn BlogRepository, slug: &str) -> Result<Post, BlogError> {
    let mut post = repository.get(slug, true).await?;
    post.publish(Utc::now())?;
    repository.update(&post).await?;
    Ok(post)
}

/// The latest published posts as RSS.
pub async fn feed(repository: &dyn BlogRepository, site_url: &str) -> Result<String, BlogError> {
    let filter = PostFilter {
        page: 1,
        page_size: FEED_LENGTH,
        ..PostFilter::default()
    };
    let (posts, _) = repository.list(filter).await?;
    let items: Vec<String> = posts.iter().map(|post| feed_item(post, site_url)).collect();
    let last_build = posts.first().map(published).unwrap_or_default();
    Ok(format!(
        "<?xml version='1.0' encoding='UTF-8'?>\n\
         <rss version='2.0'>\n\
         <channel>\n\
         \x20 <title>Cyberdyne Blog</title>\n\
         \x20 <link>{link}</link>\n\
         \x20 <description>Latest from the Cyberdyne builder collective.</description>\n\
         \x20 <lastBuildDate>{last_build}</lastBuildDate>\n\
         {items}\n\
         </channel>\n\
         </rss>\n",
        link = escape(site_url),
        items = items.join("\n"),
    ))
}

fn feed_item(post: &Post, site_url: &str) -> String {
    let link = format!("{}/blog/{}", site_url.trim_end_matches('/'), post.slug);
    format!(
        "  <item>\n\
         \x20   <title>{title}</title>\n\
         \x20   <link>{link}</link>\n\
         \x20   <guid>{id}</guid>\n\
         \x20   <pubDate>{published}</pubDate>\n\
         \x20   <description>{excerpt}</description>\n\
         \x20 </item>",
        title = escape(&post.title),
        link = escape(&link),
        id = post.id,
        published = published(post),
        excerpt = escape(&post.excerpt),
    )
}

/// ISO 8601 as Python writes it: `+00:00`, and microseconds only when there are some.
fn published(post: &Post) -> String {
    let format = |at: DateTime<Utc>| {
        let precision = match at.nanosecond() / 1000 {
            0 => SecondsFormat::Secs,
            _ => SecondsFormat::Micros,
        };
        at.to_rfc3339_opts(precision, false)
    };
    post.published_at.map(format).unwrap_or_default()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
