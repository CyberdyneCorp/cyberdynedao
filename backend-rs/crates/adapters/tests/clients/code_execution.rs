use std::time::Duration;

use cyberdyne_adapters::code_execution::{MatlabClient, PythonClient};
use cyberdyne_domain::code_execution::{
    ExecutionError, ManimRender, ManimScene, MatlabEngine, MatlabSource, PythonRun, PythonSandbox,
    WorkspaceFile,
};
use serde_json::{Value, json};

use crate::upstream::{Asked, NOWHERE, Upstream, answer, http};

fn python(upstream: &Upstream) -> PythonClient {
    PythonClient::new(http(), &upstream.url).with_poll_interval(Duration::ZERO)
}

/// Runs code whose service answers `body`.
async fn executed(body: Value) -> PythonRun {
    let upstream = Upstream::answering(200, body).await;
    python(&upstream).execute("x", "s", None).await.unwrap()
}

#[tokio::test]
async fn python_runs_as_the_user() {
    let upstream = Upstream::answering(
        200,
        json!({
            "success": true, "stdout": "45\n", "stderr": null, "result": 45,
            "artifacts": [{"name": "out.csv", "size_bytes": 3, "modified_at": 1.0}],
        }),
    )
    .await;
    let run = python(&upstream)
        .execute("print(45)", "srv-1", Some("tok"))
        .await;
    let run = run.unwrap();
    assert!(run.ok);
    assert_eq!((run.stdout.as_str(), run.stderr.as_str()), ("45\n", ""));
    assert_eq!(run.result.as_deref(), Some("45"));
    assert_eq!(
        (run.error, run.artifacts),
        (None, vec!["out.csv".to_owned()])
    );
    assert_eq!(run.session_id, "srv-1");
    let asked = upstream.only();
    assert_eq!(asked.path_and_query(), "/execute");
    assert_eq!(asked.header("authorization"), "Bearer tok");
    assert_eq!(asked.header("accept"), "application/json");
    assert_eq!(
        asked.json(),
        json!({"code": "print(45)", "session_id": "srv-1", "restricted": true})
    );
}

#[tokio::test]
async fn sessions_are_issued_by_the_sandbox() {
    let upstream = Upstream::answering(200, json!({"session_id": "srv-xyz"})).await;
    let session = python(&upstream).create_session(Some("tok-2")).await;
    assert_eq!(session.as_deref(), Ok("srv-xyz"));
    let asked = upstream.only();
    assert_eq!(asked.path_and_query(), "/sessions");
    assert_eq!(asked.header("authorization"), "Bearer tok-2");
}

#[tokio::test]
async fn malformed_parts_of_a_run_are_dropped() {
    let run = executed(json!({
        "success": false,
        "error": "NameError",
        "artifacts": ["legacy.txt", {"no_name": 1}, 42],
        "rich_outputs": [
            {"mime_type": "image/png", "artifact": "fig.png", "text": null},
            {"mime_type": "application/json", "artifact": null, "text": "{\"a\": 1}"},
            {"artifact": "no-mime.png"},
            "not-an-object",
        ],
        "variables": [
            {"name": "x", "type": "int", "repr": "42", "size_bytes": 28},
            {"name": "arr", "type": "ndarray", "repr": "[1 2 3]"},
            {"type": "int", "repr": "1"},
            "not-an-object",
        ],
    }))
    .await;
    assert!(!run.ok);
    assert_eq!(run.error.as_deref(), Some("NameError"));
    assert_eq!(run.artifacts, ["legacy.txt"]);
    let outputs: Vec<_> = run
        .rich_outputs
        .iter()
        .map(|o| {
            (
                o.mime_type.as_str(),
                o.artifact.as_deref(),
                o.text.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        outputs,
        [
            ("image/png", Some("fig.png"), None),
            ("application/json", None, Some("{\"a\": 1}")),
        ]
    );
    let variables: Vec<_> = run
        .variables
        .iter()
        .map(|v| {
            (
                v.name.as_str(),
                v.kind.as_str(),
                v.repr.as_str(),
                v.size_bytes,
            )
        })
        .collect();
    assert_eq!(
        variables,
        [
            ("x", "int", "42", Some(28)),
            ("arr", "ndarray", "[1 2 3]", None)
        ]
    );
}

#[tokio::test]
async fn absent_parts_of_a_run_are_empty() {
    let run = executed(json!({"success": true, "stdout": "", "stderr": ""})).await;
    assert!(run.ok && run.rich_outputs.is_empty() && run.variables.is_empty());
}

#[tokio::test]
async fn failures_name_the_service() {
    let upstream = Upstream::answering(500, r#"{"detail": "kaboom"}"#).await;
    let run = python(&upstream).execute("x", "s", None).await;
    let reason = r#"python_interpreter /execute 500: {"detail": "kaboom"}"#;
    assert_eq!(run, Err(ExecutionError(reason.to_owned())));
    let run = PythonClient::new(http(), NOWHERE)
        .execute("x", "s", None)
        .await;
    let reason = "All connection attempts failed";
    assert_eq!(run, Err(ExecutionError(reason.to_owned())));
}

#[tokio::test]
async fn files_are_uploaded_to_the_session() {
    let upstream = Upstream::answering(200, json!({"file": {"name": "né (1).md"}})).await;
    let file = WorkspaceFile {
        filename: "né\".md".to_owned(),
        content: b"# hi".to_vec(),
        content_type: "text/markdown",
    };
    let stored = python(&upstream)
        .upload_file(file, "srv-1", Some("tok"))
        .await;
    assert_eq!(stored.as_deref(), Ok("né (1).md"));
    let asked = upstream.only();
    assert_eq!(asked.path_and_query(), "/files?session_id=srv-1");
    assert_eq!(asked.header("authorization"), "Bearer tok");
    let body = String::from_utf8(asked.body.to_vec()).unwrap();
    assert!(
        body.contains(r#"form-data; name="file"; filename="né%22.md""#),
        "{body}"
    );
    assert!(body.contains("text/markdown\r\n\r\n# hi\r\n"), "{body}");
}

const DEMO: ManimScene<'static> = ManimScene {
    code: "from manim import *",
    scene: "Demo",
    quality: "low",
    output_format: "gif",
};

#[tokio::test]
async fn animations_are_awaited() {
    let polls = std::sync::atomic::AtomicUsize::new(0);
    let upstream = Upstream::start(move |asked: &Asked| {
        if asked.method == "POST" {
            let accepted = json!({"job_id": "job-1", "status": "queued", "session_id": "srv-7"});
            return answer(200, accepted);
        }
        if polls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            return answer(200, json!({"status": "running"}));
        }
        let artifacts = json!([{"name": "Demo.gif", "size_bytes": 9}]);
        let done = json!({"status": "succeeded", "artifacts": artifacts, "stdout": "ok"});
        answer(200, done)
    })
    .await;
    let render = python(&upstream)
        .render_manim(DEMO, "srv-1", Some("tok"))
        .await;
    let expected = ManimRender {
        ok: true,
        scene: "Demo".to_owned(),
        status: "succeeded".to_owned(),
        artifacts: vec!["Demo.gif".to_owned()],
        session_id: "srv-7".to_owned(),
        error: None,
        stdout: "ok".to_owned(),
        stderr: String::new(),
    };
    assert_eq!(render, Ok(expected));
    let asked = upstream.asked();
    let paths: Vec<String> = asked.iter().map(Asked::path_and_query).collect();
    assert_eq!(
        paths,
        ["/manim/render", "/manim/jobs/job-1", "/manim/jobs/job-1"]
    );
    assert!(
        asked
            .iter()
            .all(|a| a.header("authorization") == "Bearer tok")
    );
    assert_eq!(
        asked[0].json(),
        json!({
            "code": "from manim import *", "scene": "Demo", "quality": "low",
            "output_format": "gif", "session_id": "srv-1",
        })
    );
}

#[tokio::test]
async fn failed_animations_say_why() {
    let upstream = Upstream::start(|asked: &Asked| match asked.method.as_str() {
        "POST" => answer(200, json!({"job_id": "j"})),
        _ => answer(
            200,
            json!({"status": "failed", "error": "scene not found", "stderr": "boom"}),
        ),
    })
    .await;
    let render = python(&upstream)
        .render_manim(DEMO, "s", None)
        .await
        .unwrap();
    assert!(!render.ok && render.artifacts.is_empty());
    assert_eq!(
        (render.status.as_str(), render.stderr.as_str()),
        ("failed", "boom")
    );
    assert_eq!(render.error.as_deref(), Some("scene not found"));

    let no_job = Upstream::answering(200, json!({})).await;
    let render = python(&no_job).render_manim(DEMO, "s", None).await.unwrap();
    assert_eq!(render.error.as_deref(), Some("no job id returned"));

    let endless = Upstream::answering(200, json!({"job_id": "j", "status": "running"})).await;
    let render = python(&endless)
        .render_manim(DEMO, "s", None)
        .await
        .unwrap();
    assert_eq!(render.status, "timeout");
    assert_eq!(endless.asked().len(), 1 + 75);
}

#[tokio::test]
async fn matlab_calls_carry_the_session() {
    let upstream = Upstream::answering(
        200,
        json!({
            "ok": true, "stdout": "ans = 4", "artifacts": ["f.png"], "timed_out": false,
            "code": "int main", "diagnostics": [{"message": "m", "line": 3}, 1],
        }),
    )
    .await;
    let matlab = MatlabClient::new(http(), &upstream.url);
    let input = MatlabSource {
        source: "2+2",
        session_id: "agent-1",
        bearer: Some("tok"),
    };
    let run = matlab.run(input).await.unwrap();
    assert!(run.ok && !run.timed_out);
    assert_eq!(
        (run.stdout.as_str(), run.session_id.as_str()),
        ("ans = 4", "agent-1")
    );
    assert_eq!(matlab.plot(input).await.unwrap().artifacts, ["f.png"]);
    let checked = matlab.check(input).await.unwrap();
    assert_eq!(checked.diagnostics.len(), 1);
    assert_eq!(checked.diagnostics[0].severity, "error");
    assert_eq!(
        (checked.diagnostics[0].line, checked.diagnostics[0].col),
        (Some(3), None)
    );
    let generated = matlab.codegen(input, "cpp").await.unwrap();
    assert_eq!(
        (generated.language.as_str(), generated.code.as_str()),
        ("cpp", "int main")
    );

    let sent: Vec<(String, Value)> = upstream
        .asked()
        .iter()
        .inspect(|asked| assert_eq!(asked.header("authorization"), "Bearer tok"))
        .map(|asked| (asked.path_and_query(), asked.json()))
        .collect();
    let plain = json!({"source": "2+2", "session_id": "agent-1"});
    let with = |name: &str, value: Value| {
        let mut body = plain.clone();
        body[name] = value;
        body
    };
    assert_eq!(
        sent,
        [
            ("/v1/repl".to_owned(), with("stateful", json!(true))),
            ("/v1/plot".to_owned(), with("format", json!("png"))),
            ("/v1/check".to_owned(), plain.clone()),
            ("/v1/codegen/cpp".to_owned(), plain.clone()),
        ]
    );
}
