#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::{DateTime, Utc};
use cyberdyne_domain::leads::{Ask, AskChannel, AskDraft, AskError, AskEventKind, AskStatus};
use serde_json::json;
use uuid::Uuid;

const EDITOR: Uuid = Uuid::from_u128(1);

fn ask() -> Ask {
    let draft = AskDraft {
        channel: AskChannel::ContactForm,
        name: "  Alice  ".to_owned(),
        email: "  alice@example.com  ".to_owned(),
        body: "  Hi  ".to_owned(),
        product_slug: None,
        source_url: Some("https://cyberdyne.example/contact".to_owned()),
    };
    Ask::new(draft, Utc::now())
}

#[test]
fn a_new_ask_is_trimmed_and_records_its_creation() {
    let ask = ask();
    assert_eq!(
        (ask.name.as_str(), ask.email.as_str(), ask.body.as_str()),
        ("Alice", "alice@example.com", "Hi")
    );
    assert_eq!((ask.status, ask.owner_user_id), (AskStatus::New, None));
    assert_eq!(ask.notes_md, "");
    let [created] = ask.events.as_slice() else {
        panic!("expected one event: {:?}", ask.events);
    };
    assert_eq!(created.kind, AskEventKind::Created);
    assert_eq!(
        created.payload,
        json!({ "channel": "contact_form", "source_url": "https://cyberdyne.example/contact" })
    );
}

#[test]
fn only_listed_transitions_are_allowed() {
    use AskStatus::{Closed, InProgress, New, Triaged};
    let all = [New, Triaged, InProgress, Closed];
    for (from, allowed) in [
        (New, vec![Triaged, InProgress, Closed]),
        (Triaged, vec![InProgress, Closed]),
        (InProgress, vec![Triaged, Closed]),
        (Closed, vec![InProgress]),
    ] {
        for to in all {
            let mut ask = Ask {
                status: from,
                ..ask()
            };
            let changed = ask.transition_to(to, EDITOR, Utc::now());
            assert_eq!(changed.is_ok(), allowed.contains(&to), "{from} -> {to}");
            assert_eq!(ask.status, if changed.is_ok() { to } else { from });
        }
    }
}

#[test]
fn a_transition_leaves_an_event_and_a_refusal_says_why() {
    let mut ask = ask();
    let refused = ask.transition_to(AskStatus::New, EDITOR, Utc::now());
    assert_eq!(refused.unwrap_err().to_string(), "already new");
    ask.transition_to(AskStatus::Triaged, EDITOR, Utc::now())
        .unwrap();
    let event = ask.events.last().unwrap();
    assert_eq!(event.kind, AskEventKind::StatusChanged);
    assert_eq!(event.by_user_id, Some(EDITOR));
    assert_eq!(event.payload, json!({ "from": "new", "to": "triaged" }));
    let refused = ask.transition_to(AskStatus::New, EDITOR, Utc::now());
    assert_eq!(
        refused.unwrap_err().to_string(),
        "cannot transition triaged -> new"
    );
}

#[test]
fn notes_accumulate() {
    let mut ask = ask();
    let blank = ask.add_note("   ", EDITOR, Utc::now());
    assert!(matches!(blank, Err(AskError::Transition(_))));
    ask.add_note(" first ", EDITOR, Utc::now()).unwrap();
    assert_eq!(ask.notes_md, "first");
    let at: DateTime<Utc> = "2030-01-01T00:00:00Z".parse().unwrap();
    ask.add_note("second", EDITOR, at).unwrap();
    assert_eq!(ask.notes_md, "first\n\n---\n\nsecond");
    let event = ask.events.last().unwrap();
    assert_eq!((event.kind, event.at), (AskEventKind::NoteAdded, at));
    assert_eq!(event.payload, json!({ "text": "second" }));
}

#[test]
fn assigning_an_owner_is_recorded() {
    let (mut ask, owner) = (ask(), Uuid::from_u128(2));
    ask.assign_owner(owner, EDITOR, Utc::now());
    assert_eq!(ask.owner_user_id, Some(owner));
    let event = ask.events.last().unwrap();
    assert_eq!(event.kind, AskEventKind::OwnerAssigned);
    assert_eq!(event.payload, json!({ "owner_user_id": owner }));
}
