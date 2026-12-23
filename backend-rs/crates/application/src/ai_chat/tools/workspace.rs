//! Tools that run code or write files in the caller's workspaces.

use std::sync::LazyLock;

use cyberdyne_domain::ai_chat::attachments::ExtractionError;
use cyberdyne_domain::ai_chat::toolbox::ToolFailure;
use cyberdyne_domain::code_execution::{
    Diagnostic, ExecutionError, ManimScene, MatlabSource, PythonRun, WorkspaceFile,
};
use cyberdyne_domain::text::tail;
use regex::Regex;
use serde_json::{Value, json};
use uuid::Uuid;

use super::TutorTools;
use crate::ai_chat::tooling::{Arguments, ToolOutcome, refusal};

/// Enough of a renderer's log to show what went wrong.
const LOG_TAIL_CHARS: usize = 1500;

#[allow(clippy::unwrap_used, reason = "the patterns are constants")]
fn pattern(text: &str) -> Regex {
    Regex::new(text).unwrap()
}

/// Calls that draw. The plain MATLAB endpoint does not save figures, so such code goes to the
/// plotting one whichever tool the model picked.
static MATLAB_DRAWING: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?i)(^|[\s;])(plot3?|figure|imshow|imagesc|surf|mesh|contourf?|histogram|barh?|scatter3?|stem|stairs|loglog|semilog[xy]|polar(plot)?|pie|area|heatmap|fplot|fsurf|fmesh|quiver3?|geoplot|geoscatter|plotmatrix|spy)\s*\(",
    )
});
static MATPLOTLIB: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"(?i)\b(?:matplotlib|pyplot|pylab|seaborn)\b|\bplt\b|\bsns\b|\.plot\s*\(")
});

/// In the sandbox `plt.show()` saves nothing, so open figures are saved after the code. Names
/// have no leading underscore, which the sandbox refuses.
fn with_figure_capture(code: &str, tag: &str) -> String {
    format!(
        r#"{code}

# --- auto-capture open matplotlib figures so they render inline ---
try:
    import matplotlib.pyplot as cyb_plt
    cyb_fignums = cyb_plt.get_fignums()
    for cyb_idx in range(len(cyb_fignums)):
        cyb_plt.figure(cyb_fignums[cyb_idx]).savefig("figure_{tag}_%d.png" % (cyb_idx + 1))
    cyb_plt.close("all")
except Exception:
    pass
"#
    )
}

/// Code that saves its own figures is left alone.
fn wants_figure_capture(code: &str) -> bool {
    !code.contains("savefig") && MATPLOTLIB.is_match(code)
}

pub(super) struct Workspace {
    matlab_session: String,
    python_session: Option<String>,
    /// Keeps captured figures of different turns apart when they share a session.
    figure_tag: String,
    captures: usize,
}

impl Workspace {
    pub(super) fn new(conversation: Uuid) -> Self {
        let mut figure_tag = Uuid::new_v4().simple().to_string();
        figure_tag.truncate(8);
        Self {
            matlab_session: format!("agent-{conversation}"),
            python_session: None,
            figure_tag,
            captures: 0,
        }
    }

    pub(super) fn use_python_session(&mut self, session_id: &str) {
        if !session_id.is_empty() {
            self.python_session = Some(session_id.to_owned());
        }
    }

    fn capturing(&mut self, code: &str) -> String {
        if !wants_figure_capture(code) {
            return code.to_owned();
        }
        let tag = format!("{}_{}", self.figure_tag, self.captures);
        self.captures += 1;
        with_figure_capture(code, &tag)
    }
}

fn failure(ExecutionError(reason): ExecutionError) -> ToolFailure {
    ToolFailure(reason)
}

fn files_with(names: &[String], extensions: &[&str]) -> Vec<String> {
    let wanted = |name: &&String| {
        let name = name.to_lowercase();
        extensions.iter().any(|extension| name.ends_with(extension))
    };
    names.iter().filter(wanted).cloned().collect()
}

/// Figures the sandbox captured, then image files the code wrote.
fn python_figures(run: &PythonRun) -> Vec<String> {
    let mut figures: Vec<String> = run
        .rich_outputs
        .iter()
        .filter(|output| output.mime_type.starts_with("image/"))
        .filter_map(|output| output.artifact.clone())
        .filter(|name| !name.is_empty())
        .collect();
    for name in files_with(&run.artifacts, &[".png", ".jpg", ".jpeg", ".svg", ".gif"]) {
        if !figures.contains(&name) {
            figures.push(name);
        }
    }
    figures
}

fn diagnostics_view(diagnostics: &[Diagnostic]) -> Value {
    diagnostics
        .iter()
        .map(
            |d| json!({"severity": d.severity, "message": d.message, "line": d.line, "col": d.col}),
        )
        .collect()
}

/// The last part of a path, with the extension of the format.
fn document_name(asked: &str, extension: &str) -> String {
    let name = match asked.trim() {
        "" => "document",
        name => name,
    };
    let name = name.rsplit('/').next().unwrap_or(name);
    if name.to_lowercase().ends_with(extension) {
        return name.to_owned();
    }
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    format!("{stem}{extension}")
}

impl TutorTools {
    pub(super) async fn workspace_tool(
        &mut self,
        tool: &str,
        arguments: &Arguments,
    ) -> Option<ToolOutcome> {
        Some(match tool {
            "matlab_repl" => self.matlab_run(arguments, false).await,
            "matlab_plot" => self.matlab_run(arguments, true).await,
            "matlab_check" => self.matlab_check(arguments).await,
            "matlab_codegen" => self.matlab_codegen(arguments).await,
            "python_exec" => self.python_exec(arguments).await,
            "render_manim" => self.render_manim(arguments).await,
            "create_document" => self.create_document(arguments).await,
            _ => return None,
        })
    }

    fn matlab_source<'a>(&'a self, source: &'a str) -> MatlabSource<'a> {
        MatlabSource {
            source,
            session_id: &self.workspace.matlab_session,
            bearer: self.bearer.as_deref(),
        }
    }

    async fn matlab_run(&self, arguments: &Arguments, plot: bool) -> ToolOutcome {
        let source = arguments.text("source")?;
        if source.trim().is_empty() {
            return refusal("empty_source");
        }
        let input = self.matlab_source(source);
        let run = if plot || MATLAB_DRAWING.is_match(source) {
            self.services.matlab.plot(input).await
        } else {
            self.services.matlab.run(input).await
        }
        .map_err(failure)?;
        let figures = files_with(&run.artifacts, &[".png", ".jpg", ".jpeg", ".svg"]);
        Ok(json!({
            "ok": run.ok,
            "stdout": run.stdout,
            "stderr": run.stderr,
            "timed_out": run.timed_out,
            "artifacts": run.artifacts,
            "figures": figures,
            "session_id": run.session_id,
            "has_figure": !figures.is_empty(),
        }))
    }

    async fn matlab_check(&self, arguments: &Arguments) -> ToolOutcome {
        let source = arguments.text("source")?;
        if source.trim().is_empty() {
            return refusal("empty_source");
        }
        let checked = self.services.matlab.check(self.matlab_source(source)).await;
        let checked = checked.map_err(failure)?;
        Ok(json!({
            "ok": checked.ok,
            "diagnostics": diagnostics_view(&checked.diagnostics),
            "stdout": checked.stdout,
            "stderr": checked.stderr,
        }))
    }

    async fn matlab_codegen(&self, arguments: &Arguments) -> ToolOutcome {
        let source = arguments.text("source")?;
        let target = arguments.optional_text("target")?.unwrap_or("c");
        if source.trim().is_empty() {
            return refusal("empty_source");
        }
        let input = self.matlab_source(source);
        let generated = self.services.matlab.codegen(input, target).await;
        let generated = generated.map_err(failure)?;
        Ok(json!({
            "ok": generated.ok,
            "language": generated.language,
            "code": generated.code,
            "diagnostics": diagnostics_view(&generated.diagnostics),
            "stderr": generated.stderr,
        }))
    }

    /// One session serves the whole turn, so that files stay available between calls.
    async fn python_session(&mut self) -> Result<String, ToolFailure> {
        if let Some(session) = &self.workspace.python_session {
            return Ok(session.clone());
        }
        let bearer = self.bearer.as_deref();
        let created = self.services.python.create_session(bearer).await;
        let session = created.map_err(failure)?;
        self.workspace.python_session = Some(session.clone());
        Ok(session)
    }

    async fn python_exec(&mut self, arguments: &Arguments) -> ToolOutcome {
        let code = arguments.text("code")?;
        if code.trim().is_empty() {
            return refusal("empty_code");
        }
        let session = self.python_session().await?;
        let code = self.workspace.capturing(code);
        let bearer = self.bearer.as_deref();
        let run = self.services.python.execute(&code, &session, bearer).await;
        let run = run.map_err(failure)?;
        let figures = python_figures(&run);
        Ok(json!({
            "ok": run.ok,
            "stdout": run.stdout,
            "stderr": run.stderr,
            "result": run.result,
            "error": run.error,
            "artifacts": run.artifacts,
            "figures": figures,
            "session_id": run.session_id,
            "has_figure": !figures.is_empty(),
        }))
    }

    async fn render_manim(&mut self, arguments: &Arguments) -> ToolOutcome {
        let code = arguments.text("code")?;
        let scene = arguments.text("scene")?;
        if code.trim().is_empty() {
            return refusal("empty_code");
        }
        if scene.trim().is_empty() {
            return refusal("missing_scene");
        }
        let quality = arguments.get("quality")?.and_then(Value::as_str);
        let quality = quality.filter(|asked| ["low", "medium", "high"].contains(asked));
        let session = self.python_session().await?;
        let scene = ManimScene {
            code,
            scene,
            quality: quality.unwrap_or("low"),
            // Clients show a GIF inline, like any other figure.
            output_format: "gif",
        };
        let bearer = self.bearer.as_deref();
        let render = self.services.python.render_manim(scene, &session, bearer);
        let render = render.await.map_err(failure)?;
        let figures = files_with(&render.artifacts, &[".gif", ".mp4", ".png", ".webm"]);
        Ok(json!({
            "ok": render.ok,
            "status": render.status,
            "scene": render.scene,
            "error": render.error,
            // The renderer writes tracebacks to stdout.
            "stdout": tail(&render.stdout, LOG_TAIL_CHARS),
            "stderr": tail(&render.stderr, LOG_TAIL_CHARS),
            "artifacts": render.artifacts,
            "figures": figures,
            "session_id": render.session_id,
            "has_figure": !figures.is_empty(),
        }))
    }

    async fn create_document(&mut self, arguments: &Arguments) -> ToolOutcome {
        let content = arguments.text("content")?;
        if content.trim().is_empty() {
            return refusal("empty_content");
        }
        let format = arguments.optional_text("format")?.unwrap_or("markdown");
        let format = format.to_lowercase();
        let (extension, content_type) = match format.as_str() {
            "markdown" | "xmind" => (".md", "text/markdown"),
            "mermaid" => (".mmd", "text/plain"),
            "pdf" => (".pdf", "application/pdf"),
            _ => return Ok(json!({"error": "unsupported_format", "format": format})),
        };
        let asked = arguments.optional_text("filename")?.unwrap_or_default();
        let data = if format == "pdf" {
            let rendered = self.services.documents.render_pdf(content.to_owned(), None);
            rendered
                .await
                .map_err(|ExtractionError(reason)| ToolFailure(reason))?
        } else {
            content.as_bytes().to_vec()
        };
        let size = data.len();
        let session = self.python_session().await?;
        let file = WorkspaceFile {
            filename: document_name(asked, extension),
            content: data,
            content_type,
        };
        let bearer = self.bearer.as_deref();
        let stored = self.services.python.upload_file(file, &session, bearer);
        let stored = stored.await.map_err(failure)?;
        Ok(json!({
            "ok": true,
            "session_id": session,
            "filename": stored,
            "format": format,
            "size": size,
        }))
    }
}
