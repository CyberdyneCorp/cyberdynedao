use std::sync::Arc;

use chrono::Utc;
use cyberdyne_application::agent_chat::{AGENT_TOOLS, AgentAnswer, Routing};
use cyberdyne_application::ai_chat::TUTOR_TOOLS;
use cyberdyne_application::ai_chat::turn::Question;
use cyberdyne_application::course_finder::CatalogIndex;
use cyberdyne_domain::ai_chat::ChatError;
use cyberdyne_domain::ai_chat::attachments::{AttachmentRef, StoredFile};
use cyberdyne_domain::ai_chat::llm::LlmResponse;
use cyberdyne_domain::course_finder::CatalogEntry;
use cyberdyne_domain::courses::CourseLevel;
use cyberdyne_domain::learning::Enrollment;
use cyberdyne_domain::notebook::NoteKind;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::world::*;

fn covering(topic: &str, replies: impl IntoIterator<Item = LlmResponse>) -> World {
    World {
        texts: vec![CatalogEntry {
            course_slug: "dsp".to_owned(),
            lesson_id: None,
            text: topic.to_owned(),
        }],
        ..World::scripted(replies)
    }
}

async fn ask(world: &Arc<World>, question: Question) -> Result<AgentAnswer, ChatError> {
    let index = CatalogIndex::new(world.clone(), world.clone());
    let routing = Routing {
        index: &index,
        demand: world.as_ref(),
        user_id: USER,
    };
    let assistant = assistant(world, None, agent(world));
    assistant.answer(question, routing).await
}

fn question(world: &World, content: &str) -> Question {
    Question {
        asked_by: Some(USER),
        session_id: world.session(),
        content: content.to_owned(),
        ..Question::default()
    }
}

#[tokio::test]
async fn covered_topics_refer_to_courses() {
    let world = covering("fourier transform", [says("It decomposes signals.")]);
    let world = Arc::new(world);
    let asked = question(&world, "fourier transform");
    let answer = ask(&world, asked).await.unwrap();
    assert_eq!(answer.message.content, "It decomposes signals.");
    assert_eq!(answer.courses[0].course_slug, "dsp");
    assert_eq!((answer.unmatched_topic, answer.proposal), (None, None));
}

#[tokio::test]
async fn topics_without_a_course_are_recorded() {
    let world = Arc::new(covering("fourier transform", [says("Knead it.")]));
    let asked = question(&world, " Baking bread ");
    let answer = ask(&world, asked).await.unwrap();
    assert!(answer.courses.is_empty());
    assert_eq!(answer.unmatched_topic.as_deref(), Some("Baking bread"));
    let asked = world.asked();
    assert_eq!(
        asked[2..],
        [
            "embed Baking bread Knead it.",
            &format!("demand {USER} agent Baking bread")
        ]
    );
}

#[tokio::test]
async fn what_the_learner_did_is_fed_back() {
    let replies = [calls("get_my_learning_state", json!({})), says("Go on")];
    let world = Arc::new(World::scripted(replies));
    ask(&world, question(&world, "Next?")).await.unwrap();
    assert_eq!(world.messages.lock().unwrap().len(), 4);
    assert_eq!(world.asked()[0], format!("enrollments {USER}"));
}

#[tokio::test]
async fn attachments_ground_the_agent_too() {
    let reference = AttachmentRef {
        id: Uuid::from_u128(5),
        filename: "plan.csv".to_owned(),
        content_type: "text/csv".to_owned(),
    };
    let world = Arc::new(World {
        files: vec![StoredFile {
            reference: reference.clone(),
            is_image: false,
            data: b"week 1".to_vec(),
        }],
        ..World::scripted([says("ok")])
    });
    let asked = Question {
        attachments: vec![reference.id.to_string(), "name.txt".to_owned()],
        ..question(&world, "Read")
    };
    ask(&world, asked).await.unwrap();
    assert!(world.prompts.lock().unwrap()[0].contains("## plan.csv (text/csv)\nweek 1"));
    assert_eq!(world.messages.lock().unwrap()[0].attachments, [reference]);
}

#[tokio::test]
async fn a_missing_session_is_an_error() {
    let answer = ask(&Arc::default(), Question::default()).await;
    assert!(matches!(answer, Err(ChatError::SessionNotFound(_))));
}

#[tokio::test]
async fn a_proposal_is_returned_with_the_answer() {
    let arguments = json!({"op": "create", "title": " T ", "type": "theory", "body": " b "});
    let replies = [
        calls("propose_notebook_action", arguments),
        says("Save it?"),
    ];
    let world = Arc::new(World::scripted(replies));
    let answer = ask(&world, question(&world, "Note this")).await.unwrap();
    let proposal = answer.proposal.unwrap();
    assert_eq!(
        (proposal.operation, proposal.body.as_str()),
        ("create", "b")
    );
    assert_eq!(
        (proposal.title.as_deref(), proposal.note_type),
        (Some("T"), Some(NoteKind::Theory))
    );
}

async fn mine(world: &Arc<World>, tool: &str, arguments: Value) -> Value {
    run(&mut agent(world), tool, arguments).await
}

#[tokio::test]
async fn records_are_read_for_the_caller() {
    let world = Arc::new(World {
        courses: vec![course("intro-to-mcp", CourseLevel::Beginner)],
        finished_lessons: vec![LESSON],
        enrollments: vec![Enrollment::new(USER, "stack", Utc::now())],
        ..World::scripted([says("Start with DSP")])
    });
    let progress = mine(&world, "get_my_progress", json!({})).await;
    let expected = json!({"courses": [{
        "slug": "intro-to-mcp", "completedLessons": 1, "totalLessons": 1, "percent": 100,
        "completed": true,
    }]});
    assert_eq!(progress, expected);
    // Whose records they are is not the model's choice.
    let state = mine(
        &world,
        "get_my_learning_state",
        json!({"user_id": Uuid::nil()}),
    )
    .await;
    assert_eq!(
        state["enrollments"][0],
        json!({"pathSlug": "stack", "status": "active"})
    );
    let advice = mine(&world, "get_my_recommendations", json!({})).await;
    let expected = json!({"summary": "Start with DSP", "courses": [{
        "slug": "dsp", "title": "DSP", "level": "Beginner", "reason": "Matches your current level",
    }]});
    assert_eq!(advice, expected);
    let expected = [
        format!("started courses {USER}"),
        format!("enrollments {USER}"),
        format!("situation {USER}"),
    ];
    assert_eq!(world.asked(), expected);
    let unknown = mine(&world, "nope", json!({})).await;
    assert_eq!(unknown["error"], "unknown_tool");
}

#[tokio::test]
async fn long_notes_are_cut() {
    let world = Arc::new(World {
        notes: vec![lesson_note("dsp", &"é".repeat(5000))],
        ..World::default()
    });
    let found = mine(&world, "get_my_notes", json!({"course_slug": " dsp "})).await;
    let body = found["notes"][0]["body"].as_str().unwrap();
    assert_eq!(body.chars().count(), 600);
    assert_eq!(world.asked(), [format!("notes {USER} Some(\"dsp\")")]);
}

#[tokio::test]
async fn proposals_must_be_usable() {
    let world = Arc::default();
    let propose = async |arguments: Value| {
        let mut tools = agent(&world);
        let answer = run(&mut tools, "propose_notebook_action", arguments).await;
        (
            answer["error"].as_str().map(str::to_owned),
            tools.into_proposal(),
        )
    };
    for (arguments, reason) in [
        (json!({"op": "delete", "body": "b"}), "invalid_op"),
        (json!({"op": "create", "body": " "}), "missing_body"),
        (
            json!({"op": "append", "body": "b"}),
            "append_requires_target_note_id",
        ),
    ] {
        assert_eq!(propose(arguments).await, (Some(reason.to_owned()), None));
    }
    let append = json!({"op": "append", "body": "b", "target_note_id": "n1", "type": "made-up"});
    let (_, proposal) = propose(append).await;
    let proposal = proposal.unwrap();
    assert_eq!(
        (proposal.target_note_id.as_deref(), proposal.note_type),
        (Some("n1"), None)
    );
}

#[test]
fn both_assistants_have_the_outside_tools() {
    for tools in [&*TUTOR_TOOLS, &*AGENT_TOOLS] {
        for name in ["web_search", "youtube_transcript", "youtube_playlist"] {
            assert_eq!(
                tools.iter().filter(|tool| tool.name == name).count(),
                1,
                "{name}"
            );
        }
    }
}

#[tokio::test]
async fn another_learners_session_is_missing() {
    let world = Arc::default();
    let asked = Question {
        asked_by: Some(Uuid::from_u128(99)),
        ..question(&world, "hi")
    };
    let answer = ask(&world, asked).await;
    assert!(matches!(answer, Err(ChatError::SessionNotFound(_))));
}
