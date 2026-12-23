//! Tools over the records of the signed-in learner.

use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use cyberdyne_domain::access::{AccessTraits, WalletAccess};
use cyberdyne_domain::analytics::LearnerCounts;
use cyberdyne_domain::courses::CourseLevel;
use cyberdyne_domain::learning::{Enrollment, ModuleProgress};
use cyberdyne_domain::notebook::{Flashcard, Note, NoteContent, NoteKind};
use serde_json::{Value, json};

use crate::world::*;

async fn mine(world: &Arc<World>, tool: &str, arguments: Value) -> Value {
    let user = person(Some("ada@example.com"), None);
    run(&mut tutor(world, Some(user)), tool, arguments).await
}

#[tokio::test]
async fn visitors_have_no_records() {
    let world: Arc<World> = Arc::default();
    let tools = [
        "enroll_in_path",
        "get_my_learning",
        "set_module_progress",
        "get_my_deadlines",
        "get_path_gating",
        "get_my_dashboard",
        "get_my_course_progress",
        "get_my_courses",
        "get_my_notes",
        "get_my_notebook",
    ];
    for tool in tools {
        let refused = run(&mut tutor(&world, None), tool, json!({})).await;
        assert_eq!(refused, error("sign_in_required"), "{tool}");
    }
    assert!(world.asked().is_empty());
}

#[tokio::test]
async fn a_learner_enrolls_in_existing_paths() {
    let world: Arc<World> = Arc::default();
    let path = |slug| json!({"path_slug": slug});
    let done = mine(&world, "enroll_in_path", path("cyberdyne-stack")).await;
    assert_eq!(
        done,
        json!({"ok": true, "path_slug": "cyberdyne-stack", "status": "active"})
    );
    let missing = mine(&world, "enroll_in_path", path("nope")).await;
    assert_eq!(missing, json!({"error": "not_found", "path_slug": "nope"}));
    assert_eq!(world.asked(), [format!("enroll {USER} cyberdyne-stack")]);
}

#[tokio::test]
async fn progress_is_a_whole_percentage() {
    let world: Arc<World> = Arc::default();
    let set = |percent: Value| {
        let arguments = json!({"module_slug": "mcp-servers", "percent": percent});
        let world = world.clone();
        async move { mine(&world, "set_module_progress", arguments).await }
    };
    assert_eq!(set(json!(40)).await["ok"], true);
    assert_eq!(set(json!(101)).await, error("percent_out_of_range"));
    assert_eq!(set(json!("40")).await, error("percent_must_be_int"));
    assert_eq!(world.asked(), ["progress mcp-servers 40"]);
}

#[tokio::test]
async fn learning_deadlines_and_gates_are_told() {
    let enrollment = Enrollment {
        due_at: Some(Utc::now() + TimeDelta::hours(60)),
        ..Enrollment::new(USER, "cyberdyne-stack", Utc::now())
    };
    let world = Arc::new(World {
        enrollments: vec![enrollment],
        modules: vec![ModuleProgress::new(USER, "mcp-servers", 40, Utc::now()).unwrap()],
        ..World::default()
    });
    let learning = mine(&world, "get_my_learning", json!({})).await;
    assert_eq!(learning["enrollments"][0]["path_slug"], "cyberdyne-stack");
    assert_eq!(learning["progress"][0]["percent"], 40);

    let deadlines = mine(&world, "get_my_deadlines", json!({})).await;
    assert_eq!(deadlines[0]["path_slug"], "cyberdyne-stack");
    assert!(deadlines[0]["due_at"].is_string());

    let gates = mine(
        &world,
        "get_path_gating",
        json!({"path_slug": "cyberdyne-stack"}),
    )
    .await;
    let expected = json!([{
        "module_slug": "mcp-servers", "level": "Intermediate", "unlocked": true,
        "completed": false, "blocked_by": null, "reason": null,
    }]);
    assert_eq!(gates, expected);
}

#[tokio::test]
async fn the_dashboard_adds_averages_to_counts() {
    let world = Arc::new(World {
        counts: LearnerCounts {
            enrolled_paths: 2,
            quizzes_attempted: 2,
            best_score_sum: 180,
            quizzes_passed: 2,
            ..LearnerCounts::default()
        },
        ..World::default()
    });
    let dashboard = mine(&world, "get_my_dashboard", json!({})).await;
    assert_eq!(dashboard["enrolled_paths"], 2);
    assert_eq!(dashboard["quizzes_attempted"], 2);
    assert_eq!(dashboard["avg_quiz_score"], json!(90.0));
}

#[tokio::test]
async fn course_progress_counts_lessons() {
    let world = Arc::new(World {
        courses: vec![
            course("intro-to-mcp", CourseLevel::Beginner),
            course("other", CourseLevel::Advanced),
        ],
        finished_lessons: vec![LESSON],
        ..World::default()
    });
    let one = mine(
        &world,
        "get_my_course_progress",
        json!({"slug": "intro-to-mcp"}),
    )
    .await;
    assert_eq!(
        (&one["percent"], &one["completed"]),
        (&json!(100), &json!(true))
    );
    let missing = mine(&world, "get_my_course_progress", json!({"slug": "nope"})).await;
    assert_eq!(missing, json!({"error": "not_found", "slug": "nope"}));
    let all = mine(&world, "get_my_courses", json!({})).await;
    assert_eq!(all["courses"].as_array().unwrap().len(), 2);
    assert_eq!(all["courses"][0]["completed_lessons"], 1);
}

#[tokio::test]
async fn notes_may_be_of_one_course() {
    let note = |course: &str| lesson_note(course, &format!("about {course}"));
    let world = Arc::new(World {
        notes: vec![note("dsp"), note("mcp")],
        ..World::default()
    });
    let all = mine(&world, "get_my_notes", json!({})).await;
    assert_eq!(all["notes"].as_array().unwrap().len(), 2);
    let some = mine(&world, "get_my_notes", json!({"course_slug": "mcp"})).await;
    assert_eq!(some["notes"].as_array().unwrap().len(), 1);
    assert_eq!(some["notes"][0]["body"], "about mcp");
}

#[tokio::test]
async fn the_notebook_is_filtered_and_shows_flashcards() {
    let content = NoteContent {
        title: "Fourier".to_owned(),
        kind: NoteKind::Theory,
        body: "b".to_owned(),
        course_slug: None,
        lesson_id: None,
        code: None,
        language: None,
        run_result: None,
        plot_refs: Vec::new(),
        tags: Vec::new(),
    };
    let note = Note::new(USER, content, Utc::now()).unwrap();
    let card = Flashcard::new(note.id, "Q", "A", Utc::now()).unwrap();
    let world = Arc::new(World {
        notebook: vec![(note, vec![card])],
        ..World::default()
    });
    let found = mine(&world, "get_my_notebook", json!({})).await;
    let cards = json!([{"question": "Q", "answer": "A"}]);
    assert_eq!(found["notes"][0]["flashcards"], cards);
    let filters = json!({"query": "dft", "due": true, "type": "code"});
    mine(&world, "get_my_notebook", filters).await;
    mine(&world, "get_my_notebook", json!({"type": "made-up"})).await;
    let expected = [
        "notebook None None false",
        r#"notebook Some(Code) Some("dft") true"#,
        "notebook None None false",
    ];
    assert_eq!(world.asked(), expected);
}

#[tokio::test]
async fn the_tier_comes_from_the_wallet() {
    let world = Arc::new(World {
        access: Some(WalletAccess {
            address: "0xa".to_owned(),
            has_access_nft: true,
            token_count: 1,
            traits: AccessTraits {
                learning: true,
                ..AccessTraits::default()
            },
        }),
        ..World::default()
    });
    let none = mine(&world, "get_user_tier", json!({})).await;
    assert_eq!(none, error("no_wallet_linked"));

    let wallet = format!("0x{}", "A".repeat(40));
    let holder = person(None, Some(&wallet));
    let tier = run(
        &mut tutor(&world, Some(holder.clone())),
        "get_user_tier",
        json!({}),
    )
    .await;
    assert_eq!(
        (&tier["has_access_nft"], &tier["traits"]["learning"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(tier["traits"]["admin"], false);

    let world = Arc::default();
    let tier = run(&mut tutor(&world, Some(holder)), "get_user_tier", json!({})).await;
    assert_eq!(
        (&tier["has_access_nft"], &tier["token_count"]),
        (&json!(false), &json!(0))
    );
}
