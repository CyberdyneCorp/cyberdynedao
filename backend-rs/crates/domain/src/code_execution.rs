//! Engines that run code for a signed-in user: MATLAB and a Python sandbox.
//!
//! `bearer` is the caller's own token, so files land in their workspace. Produced files are
//! named, never inlined: clients download them, and inlining would feed them back to the model.

use async_trait::async_trait;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ExecutionError(pub String);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatlabRun {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
    pub artifacts: Vec<String>,
    pub session_id: String,
    pub timed_out: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: String,
    pub message: String,
    pub line: Option<i64>,
    pub col: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatlabCheck {
    pub ok: bool,
    pub diagnostics: Vec<Diagnostic>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatlabCodegen {
    pub ok: bool,
    pub language: String,
    pub code: String,
    pub diagnostics: Vec<Diagnostic>,
    pub stderr: String,
}

/// One MATLAB source and the workspace it runs in.
#[derive(Debug, Clone, Copy)]
pub struct MatlabSource<'a> {
    pub source: &'a str,
    pub session_id: &'a str,
    pub bearer: Option<&'a str>,
}

#[async_trait]
pub trait MatlabEngine: Send + Sync {
    /// Variables persist in the session.
    async fn run(&self, input: MatlabSource<'_>) -> Result<MatlabRun, ExecutionError>;
    /// Runs once, saving open figures as PNG files.
    async fn plot(&self, input: MatlabSource<'_>) -> Result<MatlabRun, ExecutionError>;
    async fn check(&self, input: MatlabSource<'_>) -> Result<MatlabCheck, ExecutionError>;
    async fn codegen(
        &self,
        input: MatlabSource<'_>,
        target: &str,
    ) -> Result<MatlabCodegen, ExecutionError>;
}

/// Something the sandbox captured: a figure, an HTML table, a JSON value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichOutput {
    pub mime_type: String,
    /// Workspace file, for binary outputs.
    pub artifact: Option<String>,
    /// Inline content, for text outputs.
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeVariable {
    pub name: String,
    pub kind: String,
    pub repr: String,
    pub size_bytes: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PythonRun {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
    pub result: Option<String>,
    pub error: Option<String>,
    pub artifacts: Vec<String>,
    pub session_id: String,
    pub rich_outputs: Vec<RichOutput>,
    pub variables: Vec<CodeVariable>,
}

#[derive(Debug, Clone, Copy)]
pub struct ManimScene<'a> {
    pub code: &'a str,
    pub scene: &'a str,
    pub quality: &'a str,
    pub output_format: &'a str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ManimRender {
    pub ok: bool,
    pub scene: String,
    pub status: String,
    pub artifacts: Vec<String>,
    pub session_id: String,
    pub error: Option<String>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceFile {
    pub filename: String,
    pub content: Vec<u8>,
    pub content_type: &'static str,
}

/// Sessions are issued by the sandbox, which refuses ids it did not create.
#[async_trait]
pub trait PythonSandbox: Send + Sync {
    async fn create_session(&self, bearer: Option<&str>) -> Result<String, ExecutionError>;

    async fn execute(
        &self,
        code: &str,
        session_id: &str,
        bearer: Option<&str>,
    ) -> Result<PythonRun, ExecutionError>;

    /// Returns the name the file was stored under.
    async fn upload_file(
        &self,
        file: WorkspaceFile,
        session_id: &str,
        bearer: Option<&str>,
    ) -> Result<String, ExecutionError>;

    /// Waits until the animation is rendered, has failed, or takes too long.
    async fn render_manim(
        &self,
        scene: ManimScene<'_>,
        session_id: &str,
        bearer: Option<&str>,
    ) -> Result<ManimRender, ExecutionError>;
}

/// The outcome of a lesson's code, whichever engine ran it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeRun {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
    pub artifacts: Vec<String>,
    pub session_id: String,
    pub timed_out: bool,
    /// Python only.
    pub variables: Vec<CodeVariable>,
    /// Python only.
    pub rich_outputs: Vec<RichOutput>,
}
