//! Runs the code of an interactive lesson.

use cyberdyne_domain::code_execution::{
    CodeRun, ExecutionError, MatlabEngine, MatlabSource, PythonSandbox,
};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Matlab,
    Python,
}

pub struct LessonCode<'a> {
    pub lesson_id: Uuid,
    pub user_id: Uuid,
    pub source: &'a str,
    pub language: Language,
    pub bearer: Option<&'a str>,
}

pub async fn run(
    matlab: &dyn MatlabEngine,
    python: &dyn PythonSandbox,
    code: LessonCode<'_>,
) -> Result<CodeRun, ExecutionError> {
    match code.language {
        Language::Matlab => run_matlab(matlab, code).await,
        Language::Python => run_python(python, code).await,
    }
}

/// Variables persist between the runs of one learner in one lesson.
async fn run_matlab(
    matlab: &dyn MatlabEngine,
    code: LessonCode<'_>,
) -> Result<CodeRun, ExecutionError> {
    let session_id = format!("lesson-{}-{}", code.lesson_id, code.user_id);
    let run = matlab
        .run(MatlabSource {
            source: code.source,
            session_id: &session_id,
            bearer: code.bearer,
        })
        .await?;
    Ok(CodeRun {
        ok: run.ok,
        stdout: run.stdout,
        stderr: run.stderr,
        artifacts: run.artifacts,
        session_id: run.session_id,
        timed_out: run.timed_out,
        ..CodeRun::default()
    })
}

/// The sandbox only accepts sessions it issued, so every run starts fresh.
async fn run_python(
    python: &dyn PythonSandbox,
    code: LessonCode<'_>,
) -> Result<CodeRun, ExecutionError> {
    let session_id = python.create_session(code.bearer).await?;
    let run = python
        .execute(code.source, &session_id, code.bearer)
        .await?;
    let stderr = match run.error.filter(|error| !error.is_empty()) {
        Some(error) if run.stderr.is_empty() => error,
        Some(error) => format!("{}\n{error}", run.stderr),
        None => run.stderr,
    };
    Ok(CodeRun {
        ok: run.ok,
        stdout: run.stdout,
        stderr,
        artifacts: run.artifacts,
        session_id: run.session_id,
        timed_out: false,
        variables: run.variables,
        rich_outputs: run.rich_outputs,
    })
}
