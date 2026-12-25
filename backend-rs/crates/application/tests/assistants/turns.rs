use std::sync::Arc;

use chrono::{DateTime, TimeDelta};
use cyberdyne_application::ai_chat::history::history;
use cyberdyne_application::ai_chat::turn::{Question, TurnEvent};
use cyberdyne_application::ai_chat::{TUTOR_PROMPT, prompt};
use cyberdyne_domain::ai_chat::attachments::{AttachmentRef, StoredFile};
use cyberdyne_domain::ai_chat::llm::{LlmResponse, ProviderError};
use cyberdyne_domain::ai_chat::{ChatError, ChatMessage, ChatRepository, ChatRole, ChatSession};
use futures_util::StreamExt;
use serde_json::json;
use uuid::Uuid;

use crate::world::*;

fn question(session_id: Uuid, content: &str) -> Question {
    Question {
        asked_by: Some(USER),
        session_id,
        content: content.to_owned(),
        ..Question::default()
    }
}

async fn answer(world: &Arc<World>, question: Question) -> Result<ChatMessage, ChatError> {
    let assistant = assistant(world, None, tutor(world, None));
    assistant.answer(question).await
}

async fn events(world: &Arc<World>, question: Question) -> Vec<Result<TurnEvent, ChatError>> {
    let assistant = assistant(world, None, tutor(world, None));
    assistant.stream(question).collect().await
}

fn roles(world: &World) -> Vec<ChatRole> {
    let messages = world.messages.lock().unwrap();
    messages.iter().map(|message| message.role).collect()
}

fn stored(id: u128, content_type: &str) -> StoredFile {
    StoredFile {
        reference: AttachmentRef {
            id: Uuid::from_u128(id),
            filename: format!("file-{id}"),
            content_type: content_type.to_owned(),
        },
        is_image: content_type.starts_with("image/"),
        data: b"week,topic".to_vec(),
    }
}

#[tokio::test]
async fn a_plain_answer_takes_one_round() {
    let world = Arc::new(World::scripted([says("Hello!")]));
    let session = world.session();
    let message = answer(&world, question(session, "Hi")).await.unwrap();
    assert_eq!(message.content, "Hello!");
    assert_eq!((message.tokens_in, message.tokens_out), (7, 3));
    assert_eq!(roles(&world), [ChatRole::User, ChatRole::Assistant]);
    assert_eq!(*world.prompts.lock().unwrap(), [TUTOR_PROMPT]);
}

#[tokio::test]
async fn tool_results_are_fed_back() {
    let replies = [calls("list_projects", json!({})), says("CyberSTAC.")];
    let world = Arc::new(World::scripted(replies));
    let session = world.session();
    let message = answer(&world, question(session, "Projects?"))
        .await
        .unwrap();
    assert_eq!(message.content, "CyberSTAC.");
    let expected = [
        ChatRole::User,
        ChatRole::Assistant,
        ChatRole::Tool,
        ChatRole::Assistant,
    ];
    assert_eq!(roles(&world), expected);
    let messages = world.messages.lock().unwrap();
    assert_eq!(
        messages[2].tool_call_id.as_deref(),
        Some("id-list_projects")
    );
    assert!(messages[2].content.contains("CyberSTAC"));
    assert!(messages.is_sorted_by(|a, b| a.created_at < b.created_at));
}

#[tokio::test]
async fn the_model_gets_its_own_output_back_after_a_tool() {
    let thought = json!({"type": "reasoning", "encrypted_content": "x"});
    let calling = || LlmResponse {
        provider_output: vec![thought.clone()],
        ..calls("list_projects", json!({}))
    };
    let world = Arc::new(World::scripted([
        calling(),
        says("A."),
        calling(),
        says("B."),
    ]));
    let session = world.session();
    answer(&world, question(session, "Projects?"))
        .await
        .unwrap();
    events(&world, question(session, "Again?")).await;
    let given_back = world.given_back.lock().unwrap();
    assert_eq!(given_back[..2], [json!([]), json!([thought])]);
    assert_eq!(given_back[3].as_array().unwrap().last(), Some(&thought));
}

#[tokio::test]
async fn a_model_that_only_calls_tools_is_stopped() {
    let world = Arc::new(World::scripted(vec![calls("list_projects", json!({})); 9]));
    let session = world.session();
    let message = answer(&world, question(session, "Loop")).await.unwrap();
    assert_eq!(message.role, ChatRole::Tool);
    assert_eq!(world.replies.lock().unwrap().len(), 5);
}

#[tokio::test]
async fn a_turn_needs_a_session_and_leaves_nothing_when_it_fails() {
    let world = Arc::new(World::default());
    let missing = answer(&world, question(Uuid::nil(), "Hi")).await;
    assert!(matches!(missing, Err(ChatError::SessionNotFound(_))));

    let session = world.session();
    let down = Err(ProviderError::Failed("down".to_owned()));
    world.replies.lock().unwrap().push_back(down);
    let failed = answer(&world, question(session, "Hi")).await;
    assert!(matches!(failed, Err(ChatError::Provider(_))));
    assert_eq!(roles(&world), []);
}

#[tokio::test]
async fn workspace_files_are_named_and_python_runs_beside_them() {
    let replies = || [calls("python_exec", json!({"code": "1"})), says("ok")];
    let asked = |session| Question {
        interpreter_session_id: Some("uploads".to_owned()),
        attachments: vec!["data.csv".to_owned()],
        ..question(session, "Plot it")
    };
    let world = Arc::new(World::scripted(replies()));
    answer(&world, asked(world.session())).await.unwrap();
    assert_eq!(world.asked(), ["execute uploads 1"]);
    assert!(world.prompts.lock().unwrap()[0].contains("The user attached: data.csv."));

    let world = Arc::new(World::scripted(replies()));
    events(&world, asked(world.session())).await;
    assert_eq!(world.asked(), ["execute uploads 1"]);
    assert!(world.prompts.lock().unwrap()[0].contains("The user attached: data.csv."));
}

#[tokio::test]
async fn uploads_ground_the_answer_and_stay_on_the_message() {
    let world = Arc::new(World {
        files: vec![stored(5, "text/csv")],
        ..World::scripted([says("ok")])
    });
    let asked = Question {
        attachments: vec![Uuid::from_u128(5).to_string()],
        ..question(world.session(), "What is this?")
    };
    answer(&world, asked).await.unwrap();
    let prompts = world.prompts.lock().unwrap();
    assert!(prompts[0].contains("## file-5 (text/csv)\nweek,topic"));
    assert!(!prompts[0].contains("python_exec workspace)"));
    let messages = world.messages.lock().unwrap();
    assert_eq!(messages[0].attachments, [stored(5, "text/csv").reference]);
}

#[tokio::test]
async fn images_are_seen_and_documents_read() {
    let world = Arc::new(World {
        files: vec![stored(1, "image/png"), stored(2, "text/csv")],
        sight: "a parabola",
        ..World::default()
    });
    let ids = [1, 404, 2].map(Uuid::from_u128);
    let ingested = ingestor(&world).ingest(&ids).await.unwrap();
    let texts: Vec<_> = ingested.iter().map(|file| file.text.as_str()).collect();
    assert_eq!(texts, ["a parabola", "week,topic"]);
    assert_eq!(world.asked(), ["see image/png 10", "extract text/csv"]);
}

#[tokio::test]
async fn a_stream_tells_text_then_the_message() {
    let world = Arc::new(World::scripted([says("Hello there")]));
    let events = events(&world, question(world.session(), "Hi")).await;
    let events: Vec<_> = events.into_iter().map(Result::unwrap).collect();
    let deltas = ["Hello ", "there"].map(|text| TurnEvent::Delta(text.to_owned()));
    assert_eq!(events[..2], deltas);
    assert!(matches!(&events[2], TurnEvent::Done(m) if m.content == "Hello there"));
    assert_eq!(events.len(), 3);
    assert_eq!(roles(&world), [ChatRole::User, ChatRole::Assistant]);
}

#[tokio::test]
async fn a_stream_tells_the_tools_it_runs() {
    let replies = [calls("list_paths", json!({})), says("Done")];
    let world = Arc::new(World::scripted(replies));
    let events = events(&world, question(world.session(), "Paths?")).await;
    let status = TurnEvent::Status("list_paths".to_owned());
    assert_eq!(*events[0].as_ref().unwrap(), status);
    assert_eq!(events.len(), 3);
    assert_eq!(roles(&world).len(), 4);
}

fn known(email: Option<&str>, wallet: Option<&str>) -> String {
    prompt::user_context(Some(&person(email, wallet)))
}

#[tokio::test]
async fn the_model_knows_who_it_talks_to() {
    assert_eq!(prompt::user_context(None), "");
    let context = known(Some("ada@example.com"), Some("0xabc"));
    for line in [
        "email: ada@example.com (verified)",
        "wallet: 0xabc",
        "address them as: ",
    ] {
        assert!(context.contains(line), "{context}");
    }

    let world = Arc::new(World::scripted([says("Hi Ada")]));
    let user = Some(person(Some("ada@example.com"), None));
    let assistant = assistant(&world, user.clone(), tutor(&world, user));
    let asked = question(world.session(), "Hi");
    assistant.answer(asked).await.unwrap();
    let expected = format!("{TUTOR_PROMPT}{}", known(Some("ada@example.com"), None));
    assert_eq!(*world.prompts.lock().unwrap(), [expected]);
}

#[test]
fn the_prompt_names_the_company_and_the_tools() {
    let prompt = TUTOR_PROMPT.to_lowercase();
    for words in [
        "cyberdyne",
        "five domains",
        "capture_project_idea",
        "create_ask_for_handoff",
        "confirm",
        "lookup",
        "search_cyberdyne_knowledge",
    ] {
        assert!(prompt.contains(words), "{words}");
    }
}

/// A session with messages `0`, `1`…
async fn conversation(count: i64) -> (World, Uuid) {
    let world = World::default();
    let session = world.session();
    for index in 0..count {
        let start = DateTime::UNIX_EPOCH + TimeDelta::seconds(index);
        let mut message = ChatMessage::user(session, &index.to_string(), Vec::new());
        message.created_at = start;
        world.append(&[message]).await.unwrap();
    }
    (world, session)
}

async fn page(
    (world, session): &(World, Uuid),
    limit: Option<i64>,
    before: Option<&str>,
) -> (String, Option<String>) {
    let page = history(world, *session, Some(USER), limit, before)
        .await
        .unwrap();
    let texts: String = page.messages.iter().map(|m| m.content.as_str()).collect();
    (texts, page.next_cursor)
}

#[tokio::test]
async fn history_is_whole_or_paged_backwards() {
    let talk = conversation(5).await;
    assert_eq!(page(&talk, None, None).await, ("01234".to_owned(), None));
    assert_eq!(page(&talk, Some(5), None).await, ("01234".to_owned(), None));

    let (newest, cursor) = page(&talk, Some(2), None).await;
    assert_eq!(newest, "34");
    let (middle, cursor) = page(&talk, Some(2), cursor.as_deref()).await;
    assert_eq!(middle, "12");
    let oldest = page(&talk, Some(2), cursor.as_deref()).await;
    assert_eq!(oldest, ("0".to_owned(), None));

    let (restarted, _) = page(&talk, Some(2), Some("not-a-cursor")).await;
    assert_eq!(restarted, "34");
}

#[tokio::test]
async fn an_unknown_session_has_no_history() {
    let missing = history(&World::default(), Uuid::nil(), None, None, None).await;
    assert!(matches!(missing, Err(ChatError::SessionNotFound(_))));
}

#[tokio::test]
async fn a_session_opens_only_for_the_user_who_started_it() {
    let world = Arc::new(World::default());
    let session = world.session();
    for stranger in [None, Some(Uuid::from_u128(99))] {
        let read = history(world.as_ref(), session, stranger, None, None).await;
        assert!(matches!(read, Err(ChatError::SessionNotFound(_))));
        let asked = || Question {
            asked_by: stranger,
            ..question(session, "hi")
        };
        let answered = answer(&world, asked()).await;
        assert!(matches!(answered, Err(ChatError::SessionNotFound(_))));
        let streamed = events(&world, asked()).await;
        assert!(matches!(streamed[..], [Err(ChatError::SessionNotFound(_))]));
    }
    assert!(world.messages.lock().unwrap().is_empty());
}

#[tokio::test]
async fn an_anonymous_session_opens_for_whoever_knows_its_id() {
    let world = World::default();
    let session = ChatSession::new(None, chrono::Utc::now());
    world.save_session(&session).await.unwrap();
    for caller in [None, Some(USER)] {
        assert!(
            history(&world, session.id, caller, None, None)
                .await
                .is_ok()
        );
    }
}
