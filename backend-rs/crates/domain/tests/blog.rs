#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::{DateTime, Utc};
use cyberdyne_domain::blog::{BlogError, Post, PostDraft, PostStatus, normalize_slug};

fn draft(title: &str, body: &str) -> PostDraft {
    PostDraft {
        title: title.to_owned(),
        body_md: body.to_owned(),
        ..PostDraft::default()
    }
}

fn post(draft: PostDraft) -> Post {
    Post::new(draft, Utc::now()).unwrap()
}

#[test]
fn slugs_are_normalized() {
    for (text, slug) in [
        ("Hello World", "hello-world"),
        ("  Foo Bar!  ", "foo-bar"),
        ("multi   spaces", "multi-spaces"),
        ("PunCt..Uation??", "punct-uation"),
        ("---trim---", "trim"),
        ("Olá", "ol"),
    ] {
        assert_eq!(normalize_slug(text), slug);
    }
}

#[test]
fn a_new_post_is_a_draft_with_derived_slug_and_excerpt() {
    let post = post(draft("Hello World", "paragraph 1\n\nparagraph 2"));
    assert_eq!(post.status, PostStatus::Draft);
    assert_eq!(post.slug, "hello-world");
    assert_eq!(post.excerpt, "paragraph 1");
    assert_eq!(post.published_at, None);
}

#[test]
fn explicit_slug_excerpt_and_tags_are_cleaned() {
    let post = post(PostDraft {
        slug: Some("My Custom Slug".to_owned()),
        excerpt: "hand-written".to_owned(),
        tags: ["  a ", "", "b"].map(str::to_owned).to_vec(),
        ..draft("Whatever", "x")
    });
    assert_eq!(post.slug, "my-custom-slug");
    assert_eq!(post.excerpt, "hand-written");
    assert_eq!(post.tags, ["a", "b"]);
}

#[test]
fn blank_titles_bodies_and_slugs_are_invalid() {
    for (title, body) in [("   ", "x"), ("t", "   "), ("!!!!", "x")] {
        let result = Post::new(draft(title, body), Utc::now());
        assert!(
            matches!(result, Err(BlogError::Invalid(_))),
            "{title:?} {body:?}"
        );
    }
}

#[test]
fn publishing_happens_once() {
    let mut post = post(draft("t", "x"));
    let now: DateTime<Utc> = "2030-01-01T00:00:00Z".parse().unwrap();
    post.publish(now).unwrap();
    assert_eq!(post.status, PostStatus::Published);
    assert_eq!((post.published_at, post.updated_at), (Some(now), Some(now)));
    let again = post.publish(now).unwrap_err();
    assert_eq!(again.to_string(), "already published: t");
}
