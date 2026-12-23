//! Tools that run code, write files and read meetings.

use std::sync::Arc;

use cyberdyne_application::ai_chat::TUTOR_TOOLS;
use cyberdyne_domain::code_execution::*;
use serde_json::{Value, json};

use crate::world::*;

async fn ask(world: &Arc<World>, tool: &str, arguments: Value) -> Value {
    run(&mut tutor(world, None), tool, arguments).await
}

#[tokio::test]
async fn empty_input_is_refused() {
    let world: Arc<World> = Arc::default();
    let cases = [
        ("matlab_repl", json!({"source": " "}), "empty_source"),
        ("matlab_plot", json!({}), "empty_source"),
        ("matlab_check", json!({}), "empty_source"),
        ("matlab_codegen", json!({}), "empty_source"),
        ("python_exec", json!({"code": ""}), "empty_code"),
        ("render_manim", json!({"scene": "S"}), "empty_code"),
        ("render_manim", json!({"code": "c"}), "missing_scene"),
        ("ask_meetings", json!({"question": " "}), "empty_question"),
        ("get_meeting", json!({}), "missing_meeting_id"),
        ("create_document", json!({"content": " "}), "empty_content"),
    ];
    for (tool, arguments, reason) in cases {
        assert_eq!(ask(&world, tool, arguments).await, error(reason), "{tool}");
    }
    assert!(world.asked().is_empty());
}

#[tokio::test]
async fn matlab_keeps_a_workspace_per_conversation() {
    let world = Arc::new(World {
        matlab: MatlabRun {
            ok: true,
            stdout: "ans = 4".to_owned(),
            ..MatlabRun::default()
        },
        ..World::default()
    });
    let ran = ask(&world, "matlab_repl", json!({"source": "2+2"})).await;
    assert_eq!(
        (&ran["stdout"], &ran["has_figure"]),
        (&json!("ans = 4"), &json!(false))
    );
    let session = "agent-00000000-0000-0000-0000-000000000009";
    assert_eq!(world.asked(), [format!("repl {session} Some(\"token\")")]);
}

#[tokio::test]
async fn matlab_drawings_are_plotted_whichever_tool_was_picked() {
    let world: Arc<World> = Arc::default();
    for (tool, source) in [("matlab_plot", "x"), ("matlab_repl", "x = 1; plot(x)")] {
        let ran = ask(&world, tool, json!({ "source": source })).await;
        assert_eq!(ran["figures"], json!(["figure_1.png"]));
        assert_eq!(ran["has_figure"], true);
        assert!(world.asked()[0].starts_with("plot "));
    }
    ask(&world, "matlab_repl", json!({"source": "plotted = 1"})).await;
    assert!(world.asked()[0].starts_with("repl "));
}

#[tokio::test]
async fn matlab_checks_and_generates_code() {
    let world = Arc::default();
    let checked = ask(&world, "matlab_check", json!({"source": "x"})).await;
    assert_eq!(checked["diagnostics"][0]["message"], "bad");
    let generated = ask(&world, "matlab_codegen", json!({"source": "x"})).await;
    assert_eq!(
        (&generated["language"], &generated["ok"]),
        (&json!("c"), &json!(true))
    );
}

#[tokio::test]
async fn python_uses_one_issued_session_per_turn() {
    let world: Arc<World> = Arc::default();
    let mut tools = tutor(&world, None);
    let ran = run(&mut tools, "python_exec", json!({"code": "1"})).await;
    assert_eq!(ran["session_id"], "issued");
    run(&mut tools, "python_exec", json!({"code": "2"})).await;
    run(
        &mut tools,
        "render_manim",
        json!({"code": "c", "scene": "S", "quality": "odd"}),
    )
    .await;
    let expected = [
        "session Some(\"token\")",
        "execute issued 1",
        "execute issued 2",
        "render issued S low",
    ];
    assert_eq!(world.asked(), expected);
}

#[tokio::test]
async fn python_figures_are_files_and_captured_outputs() {
    let world = Arc::new(World {
        python: PythonRun {
            ok: true,
            artifacts: vec!["plot.png".to_owned(), "data.csv".to_owned()],
            rich_outputs: vec![RichOutput {
                mime_type: "image/png".to_owned(),
                artifact: Some("captured.png".to_owned()),
                text: None,
            }],
            ..PythonRun::default()
        },
        ..World::default()
    });
    let ran = ask(&world, "python_exec", json!({"code": "1"})).await;
    assert_eq!(ran["figures"], json!(["captured.png", "plot.png"]));
    assert_eq!(ran["has_figure"], true);
}

#[tokio::test]
async fn open_figures_are_saved_under_new_names() {
    let world: Arc<World> = Arc::default();
    let mut tools = tutor(&world, None);
    let plotting = "import matplotlib.pyplot as plt\nplt.plot([1])";
    let saving = "plt.plot([1]); plt.savefig('a.png')";
    for code in [plotting, plotting, saving, "print(1)"] {
        run(&mut tools, "python_exec", json!({ "code": code })).await;
    }
    let ran = world.asked().split_off(1);
    assert!(ran[0].contains("_0_%d.png") && ran[1].contains("_1_%d.png"));
    assert!(ran[0].starts_with(&format!("execute issued {plotting}\n")));
    assert_eq!(
        ran[2..],
        [
            format!("execute issued {saving}"),
            "execute issued print(1)".to_owned()
        ]
    );
}

#[tokio::test]
async fn animations_are_figures_and_failures_keep_their_log() {
    let world = Arc::new(World {
        animation: ManimRender {
            ok: true,
            status: "succeeded".to_owned(),
            artifacts: vec!["S.gif".to_owned()],
            stdout: format!("start{}Traceback", "x".repeat(2000)),
            ..ManimRender::default()
        },
        ..World::default()
    });
    let rendered = ask(&world, "render_manim", json!({"code": "c", "scene": "S"})).await;
    assert_eq!(
        (&rendered["figures"], &rendered["has_figure"]),
        (&json!(["S.gif"]), &json!(true))
    );
    let log = rendered["stdout"].as_str().unwrap();
    assert!(log.ends_with("Traceback") && log.len() == 1500);
}

#[tokio::test]
async fn documents_are_written_to_the_workspace() {
    let world: Arc<World> = Arc::default();
    let cases = [
        ("notes.txt", "markdown", "notes.md", "text/markdown", "# Hi"),
        ("a/map", "mermaid", "map.mmd", "text/plain", "# Hi"),
        ("", "pdf", "document.pdf", "application/pdf", "%PDF # Hi"),
    ];
    for (asked, format, name, kind, content) in cases {
        let arguments = json!({"filename": asked, "content": "# Hi", "format": format});
        let written = ask(&world, "create_document", arguments).await;
        let expected = json!({
            "ok": true, "session_id": "issued", "filename": name, "format": format,
            "size": content.len(),
        });
        assert_eq!(written, expected);
        assert_eq!(
            world.asked()[1],
            format!("upload issued {name} {kind} {content}")
        );
    }
}

#[tokio::test]
async fn meetings_are_those_of_the_caller() {
    let world: Arc<World> = Arc::default();
    let reply = ask(&world, "ask_meetings", json!({"question": "What?"})).await;
    assert_eq!(reply, json!({"reply": "We agreed."}));
    assert_eq!(world.asked(), ["ask What? Some(\"token\")"]);
    let listed = ask(&world, "list_meetings", json!({})).await;
    assert_eq!(listed["meetings"][0]["headline"], "Sync");
    let meeting = ask(&world, "get_meeting", json!({"meeting_id": "m1"})).await;
    assert_eq!(
        (&meeting["abstract"], &meeting["transcript"]),
        (&json!("Short"), &json!("Hello all"))
    );
    let missing = ask(&world, "get_meeting", json!({"meeting_id": "zz"})).await;
    assert_eq!(missing, json!({"error": "not_found", "meeting_id": "zz"}));
}

/// Every run is a new process: promising more makes the model write code that fails.
#[test]
fn python_does_not_promise_to_keep_variables() {
    let describe = |name: &str| {
        let tool = TUTOR_TOOLS.iter().find(|tool| tool.name == name).unwrap();
        tool.description.to_lowercase()
    };
    let python = describe("python_exec");
    for words in ["variables", "do not carry over", "files", "persist"] {
        assert!(python.contains(words), "{words}");
    }
    assert!(!python.contains("variables and files persist"));
    let manim = describe("render_manim");
    assert!(manim.contains("variables do not carry over"));
    assert!(!manim.contains("stateful interpreter session"));
}
