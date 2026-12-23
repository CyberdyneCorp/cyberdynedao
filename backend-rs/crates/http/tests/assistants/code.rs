use std::sync::Arc;

use async_trait::async_trait;
use axum::http::StatusCode;
use cyberdyne_domain::code_execution::{
    CodeVariable, ExecutionError, ManimRender, ManimScene, MatlabCheck, MatlabCodegen,
    MatlabEngine, MatlabRun, MatlabSource, PythonRun, PythonSandbox, RichOutput, WorkspaceFile,
};
use cyberdyne_testkit::with_state;
use serde_json::json;
use uuid::Uuid;

struct Engine;

#[async_trait]
impl MatlabEngine for Engine {
    async fn run(&self, input: MatlabSource<'_>) -> Result<MatlabRun, ExecutionError> {
        if input.source == "crash" {
            return Err(ExecutionError("secret".to_owned()));
        }
        Ok(MatlabRun {
            ok: true,
            stdout: format!("ran: {}", input.source),
            session_id: input.session_id.to_owned(),
            ..MatlabRun::default()
        })
    }

    async fn plot(&self, _: MatlabSource<'_>) -> Result<MatlabRun, ExecutionError> {
        unreachable!("lessons only run code")
    }

    async fn check(&self, _: MatlabSource<'_>) -> Result<MatlabCheck, ExecutionError> {
        unreachable!("lessons only run code")
    }

    async fn codegen(&self, _: MatlabSource<'_>, _: &str) -> Result<MatlabCodegen, ExecutionError> {
        unreachable!("lessons only run code")
    }
}

#[async_trait]
impl PythonSandbox for Engine {
    async fn create_session(&self, _: Option<&str>) -> Result<String, ExecutionError> {
        Ok("srv-1".to_owned())
    }

    async fn execute(
        &self,
        _: &str,
        session_id: &str,
        _: Option<&str>,
    ) -> Result<PythonRun, ExecutionError> {
        Ok(PythonRun {
            ok: true,
            stdout: "done".to_owned(),
            session_id: session_id.to_owned(),
            variables: vec![CodeVariable {
                name: "x".to_owned(),
                kind: "int".to_owned(),
                repr: "42".to_owned(),
                size_bytes: Some(28),
            }],
            rich_outputs: vec![RichOutput {
                mime_type: "image/png".to_owned(),
                artifact: Some("plot.png".to_owned()),
                text: None,
            }],
            ..PythonRun::default()
        })
    }

    async fn upload_file(
        &self,
        _: WorkspaceFile,
        _: &str,
        _: Option<&str>,
    ) -> Result<String, ExecutionError> {
        unreachable!("lessons only run code")
    }

    async fn render_manim(
        &self,
        _: ManimScene<'_>,
        _: &str,
        _: Option<&str>,
    ) -> Result<ManimRender, ExecutionError> {
        unreachable!("lessons only run code")
    }
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn lessons_run_code_on_either_engine() {
    with_state(
        |state| {
            state.matlab = Arc::new(Engine);
            state.python = Arc::new(Engine);
        },
        |client, _| async move {
            let (lesson, user) = (Uuid::new_v4(), Uuid::from_u128(9));
            let path = format!("/api/v1/lessons/{lesson}/code/run");
            let learner = client.with_token(format!("user:{user}"));
            let run = learner.post(&path, json!({"source": "2 + 2"})).await;
            assert_eq!(run.status, StatusCode::OK);
            assert_eq!(
                run.json(),
                json!({
                    "ok": true, "stdout": "ran: 2 + 2", "stderr": "", "artifacts": [],
                    "sessionId": format!("lesson-{lesson}-{user}"), "timedOut": false,
                    "variables": [], "richOutputs": [],
                })
            );
            let run = learner
                .post(&path, json!({"source": "x = 42", "language": "python"}))
                .await;
            let body = run.json();
            let variable = json!([{"name": "x", "type": "int", "repr": "42", "sizeBytes": 28}]);
            assert_eq!(body["variables"], variable);
            let output = json!([{"mimeType": "image/png", "artifact": "plot.png", "text": null}]);
            assert_eq!(body["richOutputs"], output);
        },
    )
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn code_needs_a_source_a_person_and_an_engine() {
    with_state(
        |state| state.matlab = Arc::new(Engine),
        |client, _| async move {
            let path = format!("/api/v1/lessons/{}/code/run", Uuid::nil());
            let learner = client.with_token(format!("user:{}", Uuid::from_u128(9)));
            let service = client.with_token("service:bot");
            for (caller, source, status) in [
                (&client, "1", 401),
                (&service, "1", 403),
                (&learner, "", 422),
                (&learner, "crash", 500),
            ] {
                let reply = caller.post(&path, json!({ "source": source })).await;
                assert_eq!(reply.status.as_u16(), status);
                assert!(!String::from_utf8_lossy(&reply.bytes).contains("secret"));
            }
        },
    )
    .await;
}
