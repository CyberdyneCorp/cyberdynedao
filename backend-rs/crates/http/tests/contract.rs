//! Replays requests recorded from FastAPI for every operation: same verdict, same 422 body.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::BTreeMap;

use cyberdyne_http::contract::{CONTRACT, FieldError};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Case {
    method: String,
    path: String,
    param: Option<BTreeMap<String, String>>,
    query: Option<Vec<(String, String)>>,
    /// The outer option is presence: a recorded null body is a case of its own.
    #[serde(default, deserialize_with = "present")]
    body: Option<Value>,
    errors: Value,
}

fn present<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(input).map(Some)
}

fn validate(case: &Case) -> Vec<FieldError> {
    let operation = CONTRACT
        .operation(&case.method, &case.path)
        .expect("a known operation");
    let mut errors = Vec::new();
    if let Some(param) = &case.param {
        let sent: Vec<_> = param.clone().into_iter().collect();
        CONTRACT.path(operation, &sent, &mut errors);
        // One parameter is recorded at a time.
        errors.retain(|error| error.kind != "missing");
    } else if let Some(query) = &case.query {
        CONTRACT.query(operation, query, &mut errors);
        errors.retain(|error| error.kind != "missing");
    } else if let Some(body) = &case.body {
        CONTRACT.body(operation, body, &mut errors);
    }
    errors
}

#[test]
fn every_recorded_request_gets_the_same_verdict() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("fixtures/validation.json")).unwrap();
    assert!(cases.len() > 3000);
    let different: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let actual = json!(validate(case));
            (actual != case.errors).then(|| {
                format!(
                    "{} {}\n  want {}\n  got  {actual}",
                    case.method, case.path, case.errors
                )
            })
        })
        .collect();
    let shown = different
        .iter()
        .take(12)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        different.is_empty(),
        "{} of {} differ:\n{shown}",
        different.len(),
        cases.len()
    );
}

#[test]
fn values_are_coerced_and_names_normalized() {
    let operation = CONTRACT
        .operation("POST", "/api/v1/admin/concepts")
        .unwrap();
    let body = json!({
        "slug": "a", "title": "t", "domain": "d", "summary": "s",
        "related_lessons": ["550E8400E29B41D4A716446655440000"],
    });
    let mut errors = Vec::new();
    let checked = CONTRACT.body(operation, &body, &mut errors);
    assert_eq!(errors, []);
    assert_eq!(
        checked["relatedLessons"],
        json!(["550e8400-e29b-41d4-a716-446655440000"])
    );
    assert!(
        checked.get("formula").is_none(),
        "absent fields stay absent"
    );

    let body = json!({
        "slug": "a", "title": "t", "domain": "d", "summary": "s", "related_lessons": 1,
    });
    CONTRACT.body(operation, &body, &mut errors);
    let failed = std::mem::take(&mut errors);
    assert_eq!(json!(failed)[0]["loc"], json!(["body", "related_lessons"]));

    let operation = CONTRACT.operation("GET", "/api/v1/concepts").unwrap();
    let sent = [("limit".to_owned(), " 1_0 ".to_owned())];
    assert_eq!(
        CONTRACT.query(operation, &sent, &mut errors),
        json!({ "limit": 10 })
    );
    assert_eq!(errors, []);
}
