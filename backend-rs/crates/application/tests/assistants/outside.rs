//! Lesson code, web search and YouTube.

use std::sync::Arc;

use cyberdyne_application::code::{self, Language, LessonCode};
use cyberdyne_application::{websearch, youtube};
use cyberdyne_domain::code_execution::*;
use cyberdyne_domain::websearch::SearchError;
use cyberdyne_domain::youtube::{PlaylistVideo, YouTubeError};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::world::*;

const VIDEO: &str = "dQw4w9WgXcQ";
const PLAYLIST: &str = "PL0123456789ab";

async fn lesson(world: &World, user_id: Uuid, language: Language) -> CodeRun {
    let code = LessonCode {
        lesson_id: LESSON,
        user_id,
        source: "x = 1",
        language,
        bearer: Some("token"),
    };
    code::run(world, world, code).await.unwrap()
}

#[tokio::test]
async fn matlab_lessons_keep_a_session_per_learner() {
    let world = World {
        matlab: MatlabRun {
            ok: true,
            stdout: "x = 1".to_owned(),
            ..MatlabRun::default()
        },
        ..World::default()
    };
    assert_eq!(Language::default(), Language::Matlab);
    let ran = lesson(&world, USER, Language::default()).await;
    assert_eq!(
        (ran.stdout.as_str(), ran.variables, ran.rich_outputs),
        ("x = 1", vec![], vec![])
    );
    lesson(&world, Uuid::nil(), Language::Matlab).await;
    let session = |user| format!("repl lesson-{LESSON}-{user} Some(\"token\")");
    assert_eq!(world.asked(), [session(USER), session(Uuid::nil())]);
}

#[tokio::test]
async fn python_lessons_show_errors_and_variables() {
    let variable = CodeVariable {
        name: "x".to_owned(),
        kind: "int".to_owned(),
        repr: "1".to_owned(),
        size_bytes: None,
    };
    let mut world = World {
        python: PythonRun {
            stderr: "warning".to_owned(),
            error: Some("NameError".to_owned()),
            variables: vec![variable.clone()],
            ..PythonRun::default()
        },
        ..World::default()
    };
    let ran = lesson(&world, USER, Language::Python).await;
    assert_eq!((ran.ok, ran.stderr.as_str()), (false, "warning\nNameError"));
    assert_eq!(
        (ran.variables, ran.session_id.as_str()),
        (vec![variable], "issued")
    );
    assert_eq!(
        world.asked(),
        ["session Some(\"token\")", "execute issued x = 1"]
    );

    world.python.stderr = String::new();
    let ran = lesson(&world, USER, Language::Python).await;
    assert_eq!(ran.stderr, "NameError");
}

#[tokio::test]
async fn searches_are_trimmed_and_bounded() {
    let world = World::default();
    let found = websearch::search(Some(&world), "  paris ", 999)
        .await
        .unwrap();
    assert_eq!(found.query, "paris");
    assert_eq!(world.asked(), ["search paris 20"]);
    let empty = websearch::search(Some(&world), "  ", 10).await;
    assert_eq!(empty, Err(SearchError::EmptyQuery));
    let none = websearch::search(None, "paris", 10).await;
    assert_eq!(none, Err(SearchError::Unconfigured));
}

#[tokio::test]
async fn links_and_ids_lead_to_youtube() {
    let world = World::default();
    let link = format!("https://youtu.be/{VIDEO}?t=3");
    youtube::transcript(&world, &link, " ").await.unwrap();
    youtube::transcript(&world, VIDEO, " pt ").await.unwrap();
    let link = format!("https://www.youtube.com/watch?v={VIDEO}&list={PLAYLIST}");
    youtube::playlist(&world, &link).await.unwrap();
    let expected = [
        format!("transcript {VIDEO} en"),
        format!("transcript {VIDEO} pt"),
        format!("playlist {PLAYLIST}"),
    ];
    assert_eq!(world.asked(), expected);
    let invalid = youtube::transcript(&world, " ", "en").await;
    assert!(matches!(invalid, Err(YouTubeError::InvalidReference(_))));
}

async fn ask(world: World, tool: &str, arguments: Value) -> Value {
    // Both assistants route these tools; one is enough to test the answers.
    run(&mut agent(&Arc::new(world)), tool, arguments).await
}

#[tokio::test]
async fn the_web_is_searched_for_the_model() {
    let world: Arc<World> = Arc::default();
    let arguments = json!({"query": "q", "num_results": "5"});
    let found = run(&mut tutor(&world, None), "web_search", arguments).await;
    let expected = json!({
        "query": "q", "answer": "A",
        "results": [{"title": "T", "url": "https://t.example", "snippet": "S"}],
    });
    assert_eq!(found, expected);
    run(
        &mut agent(&world),
        "web_search",
        json!({"query": "q", "num_results": "many"}),
    )
    .await;
    assert_eq!(world.asked(), ["search q 5", "search q 10"]);

    for (failure, reason) in [
        (SearchError::Unconfigured, "web search is not configured"),
        (
            SearchError::Provider("quota".to_owned()),
            "search engine error: quota",
        ),
    ] {
        let world = World {
            search: Some(failure),
            ..World::default()
        };
        assert_eq!(
            ask(world, "web_search", json!({"query": "q"})).await,
            error(reason)
        );
    }
}

#[tokio::test]
async fn transcripts_are_cut_for_the_model() {
    for (length, truncated) in [(100, false), (9000, true)] {
        let world = World {
            transcript: "é".repeat(length),
            ..World::default()
        };
        let found = ask(world, "youtube_transcript", json!({"video": VIDEO})).await;
        assert_eq!(found["truncated"], truncated);
        assert_eq!(
            found["text"].as_str().unwrap().chars().count(),
            length.min(8000)
        );
        assert_eq!(
            found["url"],
            format!("https://www.youtube.com/watch?v={VIDEO}")
        );
    }
    let world = World {
        youtube: Some(YouTubeError::TranscriptUnavailable("none".to_owned())),
        ..World::default()
    };
    let none = ask(world, "youtube_transcript", json!({"video": VIDEO})).await;
    assert_eq!(none, error("no transcript available for that video"));
    let invalid = ask(
        World::default(),
        "youtube_transcript",
        json!({"video": "zz"}),
    )
    .await;
    assert_eq!(invalid, error("not a valid YouTube video URL or id"));
}

#[tokio::test]
async fn playlists_are_cut_for_the_model() {
    let video = PlaylistVideo {
        video_id: VIDEO.to_owned(),
        title: "V".to_owned(),
        duration_s: None,
    };
    let world = Arc::new(World {
        videos: vec![video; 150],
        ..World::default()
    });
    let arguments = json!({ "playlist": PLAYLIST });
    let found = run(
        &mut tutor(&world, None),
        "youtube_playlist",
        arguments.clone(),
    )
    .await;
    assert_eq!(
        (&found["title"], &found["videoCount"]),
        (&json!("PL"), &json!(150))
    );
    assert_eq!(found["videos"].as_array().unwrap().len(), 100);

    let world = World {
        youtube: Some(YouTubeError::PlaylistNotFound("x".to_owned())),
        ..World::default()
    };
    let missing = ask(world, "youtube_playlist", arguments).await;
    assert_eq!(missing, error("playlist not found or private"));
}
