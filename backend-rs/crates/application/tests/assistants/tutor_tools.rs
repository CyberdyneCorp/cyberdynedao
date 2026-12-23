//! Tools about public content, and those that reach people.

use std::sync::Arc;

use cyberdyne_application::ai_chat::tooling::Toolset;
use cyberdyne_domain::ai_chat::llm::ToolCall;
use cyberdyne_domain::courses::CourseLevel;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::world::*;

async fn ask(world: &Arc<World>, tool: &str, arguments: Value) -> Value {
    run(&mut tutor(world, None), tool, arguments).await
}

fn with_course() -> Arc<World> {
    Arc::new(World {
        courses: vec![course("intro-to-mcp", CourseLevel::Beginner)],
        ..World::default()
    })
}

#[tokio::test]
async fn catalog_items_are_found_by_slug() {
    let world = Arc::default();
    let projects = ask(&world, "list_projects", json!({})).await;
    assert_eq!(projects[0]["name"], "CyberSTAC");
    let paths = ask(&world, "list_paths", json!({})).await;
    assert_eq!(paths[0]["module_slugs"], json!(["mcp-servers"]));

    let module = ask(&world, "lookup_module", json!({"slug": "mcp-servers"})).await;
    assert_eq!(module["topics"], json!(["MCP", "FastMCP"]));
    let product = ask(&world, "lookup_product", json!({"slug": "train"})).await;
    assert_eq!(
        (&product["price_cents"], &product["is_purchasable"]),
        (&json!(29900), &json!(true))
    );

    for tool in [
        "lookup_module",
        "lookup_product",
        "lookup_blog_post",
        "get_course",
    ] {
        let missing = ask(&world, tool, json!({"slug": "nope"})).await;
        assert_eq!(
            missing,
            json!({"error": "not_found", "slug": "nope"}),
            "{tool}"
        );
    }
    let odd = ask(&world, "lookup_module", json!({"slug": 5})).await;
    assert_eq!(odd, json!({"error": "not_found", "slug": 5}));
}

#[tokio::test]
async fn posts_and_treasury_are_public() {
    let world = Arc::default();
    let posts = ask(&world, "list_blog_posts", json!({})).await;
    assert_eq!(
        (&posts["total"], &posts["posts"][0]["slug"]),
        (&json!(1), &json!("hello"))
    );
    let post = ask(&world, "lookup_blog_post", json!({"slug": "hello"})).await;
    assert_eq!(post["body_md"], "# Hello");
    let treasury = ask(&world, "get_dao_treasury", json!({})).await;
    assert_eq!(
        (&treasury["total_usd_value"], &treasury["holders"]),
        (&json!(1234.5), &json!(7))
    );
}

#[tokio::test]
async fn courses_are_listed_by_level() {
    let world = with_course();
    let all = ask(&world, "list_courses", json!({})).await;
    assert_eq!(
        (&all[0]["slug"], &all[0]["lesson_count"]),
        (&json!("intro-to-mcp"), &json!(1))
    );
    let none = ask(&world, "list_courses", json!({"level": "Advanced"})).await;
    assert_eq!(none, json!([]));
    let course = ask(&world, "get_course", json!({"slug": "intro-to-mcp"})).await;
    assert_eq!(course["lessons"][0]["title"], "What is MCP");
}

#[tokio::test]
async fn quizzes_do_not_give_answers_away() {
    let world = Arc::default();
    let quiz = ask(&world, "get_lesson_quiz", json!({"lesson_id": LESSON})).await;
    let question = &quiz["questions"][0];
    assert_eq!(question["prompt"], "2 + 2 = ?");
    assert_eq!(question["options"].as_array().unwrap().len(), 2);
    assert!(!quiz.to_string().contains("correct"), "{quiz}");
    let missing = ask(&world, "get_lesson_quiz", json!({"lesson_id": Uuid::nil()})).await;
    assert_eq!(missing["error"], "not_found");
    let invalid = ask(&world, "get_lesson_quiz", json!({"lesson_id": "x"})).await;
    assert_eq!(invalid, error("invalid_lesson_id"));
}

#[tokio::test]
async fn knowledge_search_points_to_the_other_tools() {
    let world = Arc::default();
    let found = ask(
        &world,
        "search_cyberdyne_knowledge",
        json!({"query": "rag"}),
    )
    .await;
    assert!(found["summary"].as_str().unwrap().contains("lookup_module"));
    let empty = ask(&world, "search_cyberdyne_knowledge", json!({"query": " "})).await;
    assert_eq!(empty, error("empty_query"));
}

#[tokio::test]
async fn unusable_calls_are_explained() {
    let world = Arc::default();
    let unknown = ask(&world, "nope", json!({})).await;
    assert_eq!(unknown, json!({"error": "unknown_tool", "tool": "nope"}));
    let call = ToolCall {
        arguments_json: "{bad".to_owned(),
        ..call("list_projects", json!({}))
    };
    let answer = tutor(&world, None).run(&call).await;
    assert_eq!(answer, r#"{"error": "invalid_arguments_json"}"#);
}

#[tokio::test]
async fn a_visitor_is_handed_over() {
    let world: Arc<World> = Arc::default();
    let incomplete = ask(&world, "create_ask_for_handoff", json!({"name": "A"})).await;
    assert_eq!(incomplete, error("missing_required_fields"));
    assert!(world.handoffs.lock().unwrap().is_empty());

    let ask_for =
        json!({"name": "Ada", "email": "a@b.co", "body": "Call me", "product_slug": "train"});
    let done = ask(&world, "create_ask_for_handoff", ask_for).await;
    let handoffs = world.handoffs.lock().unwrap();
    assert_eq!(
        (&done["ok"], &done["ask_id"]),
        (&json!(true), &json!(handoffs[0].id))
    );
    assert_eq!(handoffs[0].product_slug.as_deref(), Some("train"));
}

#[tokio::test]
async fn a_project_idea_becomes_one_readable_text() {
    let world: Arc<World> = Arc::default();
    let mut idea = json!({
        "name": "Ada", "email": "a@b.co", "project_title": "Orchard", "description": "Maps",
        "scope": "ongoing", "budget_range": "10k", "timeline": " ", "domain": "geo",
    });
    let done = ask(&world, "capture_project_idea", idea.clone()).await;
    assert_eq!(done["captured"]["timeline"], Value::Null);
    let expected =
        "# Orchard\n\nMaps\n\n- **Scope:** ongoing\n- **Budget:** 10k\n- **Domain:** geo";
    assert_eq!(world.handoffs.lock().unwrap()[0].body, expected);

    idea["project_title"] = json!("");
    let refused = ask(&world, "capture_project_idea", idea).await;
    assert_eq!(refused, error("missing_required_fields"));
}

#[tokio::test]
async fn known_people_need_not_give_their_email() {
    let world: Arc<World> = Arc::default();
    let mut tools = tutor(&world, Some(person(Some("ada@example.com"), None)));
    let idea = json!({"name": "Ada", "project_title": "T", "description": "D"});
    run(&mut tools, "capture_project_idea", idea).await;
    run(&mut tools, "create_ask_for_handoff", json!({"body": "Hi"})).await;
    let explicit = json!({"email": "other@example.com", "body": "Hi"});
    run(&mut tools, "create_ask_for_handoff", explicit).await;
    let handoffs = world.handoffs.lock().unwrap();
    let emails: Vec<_> = handoffs.iter().map(|h| h.email.as_str()).collect();
    assert_eq!(
        emails,
        ["ada@example.com", "ada@example.com", "other@example.com"]
    );
}
