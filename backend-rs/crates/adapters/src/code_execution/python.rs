use std::time::Duration;

use async_trait::async_trait;
use cyberdyne_domain::code_execution::{
    CodeVariable, ExecutionError, ManimRender, ManimScene, PythonRun, PythonSandbox, RichOutput,
    WorkspaceFile,
};
use cyberdyne_domain::python_json::to_str;
use reqwest::multipart::{Form, Part};
use reqwest::{Client, Method};
use serde_json::{Value, json};

use crate::web::{Backend, is_truthy, items, optional_text, text};

/// Animations are rendered by a job, asked about until it ends or takes too long.
const POLL_INTERVAL: Duration = Duration::from_secs(2);
const POLL_BUDGET: Duration = Duration::from_secs(150);
const ENDED: [&str; 4] = ["succeeded", "failed", "error", "cancelled"];

pub struct PythonClient {
    backend: Backend,
    poll_interval: Duration,
}

impl PythonClient {
    pub fn new(http: Client, base_url: &str) -> Self {
        Self {
            backend: Backend::new("python_interpreter", base_url, http),
            poll_interval: POLL_INTERVAL,
        }
    }

    /// Asks more often, as many times.
    pub fn with_poll_interval(self, poll_interval: Duration) -> Self {
        Self {
            poll_interval,
            ..self
        }
    }

    async fn post(
        &self,
        path: &str,
        body: Value,
        bearer: Option<&str>,
    ) -> Result<Value, ExecutionError> {
        let answer = self.backend.post(path, &body, bearer).await;
        answer.map_err(ExecutionError)
    }

    /// The job once it has ended, or `None` when it takes too long.
    async fn finished_job(
        &self,
        job_id: &str,
        bearer: Option<&str>,
    ) -> Result<Option<Value>, ExecutionError> {
        let path = format!("/manim/jobs/{job_id}");
        for _ in 0..POLL_BUDGET.as_secs() / POLL_INTERVAL.as_secs() {
            let job = self.backend.get(&path, bearer).await;
            let job = job.map_err(ExecutionError)?;
            if ENDED.contains(&text(&job, "status").as_str()) {
                return Ok(Some(job));
            }
            tokio::time::sleep(self.poll_interval).await;
        }
        Ok(None)
    }
}

/// Files are listed as objects or as bare names.
fn artifact_names(body: &Value) -> Vec<String> {
    items(&body["artifacts"])
        .iter()
        .filter_map(|artifact| artifact["name"].as_str().or(artifact.as_str()))
        .map(str::to_owned)
        .collect()
}

fn present(body: &Value, name: &str) -> Option<String> {
    let field = &body[name];
    (!field.is_null()).then(|| to_str(field))
}

fn rich_output(output: &Value) -> Option<RichOutput> {
    Some(RichOutput {
        mime_type: output["mime_type"]
            .as_str()
            .filter(|mime| !mime.is_empty())?
            .to_owned(),
        artifact: output["artifact"].as_str().map(str::to_owned),
        text: output["text"].as_str().map(str::to_owned),
    })
}

fn variable(variable: &Value) -> Option<CodeVariable> {
    Some(CodeVariable {
        name: variable["name"]
            .as_str()
            .filter(|name| !name.is_empty())?
            .to_owned(),
        kind: text(variable, "type"),
        repr: text(variable, "repr"),
        size_bytes: variable["size_bytes"].as_i64(),
    })
}

fn failed_render(scene: &str, status: &str, session_id: String, error: String) -> ManimRender {
    ManimRender {
        scene: scene.to_owned(),
        status: status.to_owned(),
        session_id,
        error: Some(error),
        ..ManimRender::default()
    }
}

#[async_trait]
impl PythonSandbox for PythonClient {
    async fn create_session(&self, bearer: Option<&str>) -> Result<String, ExecutionError> {
        let session = self.post("/sessions", json!({}), bearer).await?;
        present(&session, "session_id").ok_or_else(|| ExecutionError("'session_id'".to_owned()))
    }

    async fn execute(
        &self,
        code: &str,
        session_id: &str,
        bearer: Option<&str>,
    ) -> Result<PythonRun, ExecutionError> {
        let body = json!({"code": code, "session_id": session_id, "restricted": true});
        let run = self.post("/execute", body, bearer).await?;
        Ok(PythonRun {
            ok: is_truthy(&run["success"]),
            stdout: text(&run, "stdout"),
            stderr: text(&run, "stderr"),
            result: present(&run, "result"),
            error: present(&run, "error"),
            artifacts: artifact_names(&run),
            session_id: session_id.to_owned(),
            rich_outputs: items(&run["rich_outputs"])
                .iter()
                .filter_map(rich_output)
                .collect(),
            variables: items(&run["variables"])
                .iter()
                .filter_map(variable)
                .collect(),
        })
    }

    async fn upload_file(
        &self,
        file: WorkspaceFile,
        session_id: &str,
        bearer: Option<&str>,
    ) -> Result<String, ExecutionError> {
        let part = Part::bytes(file.content)
            // A quote would end the name in the header.
            .file_name(file.filename.replace('"', "%22"))
            .mime_str(file.content_type)
            .map_err(|error| ExecutionError(error.to_string()))?;
        let form = Form::new().percent_encode_noop().part("file", part);
        let request = self
            .backend
            .request(Method::POST, "/files", bearer)
            .query(&[("session_id", session_id)])
            .multipart(form);
        let stored = self.backend.read("/files", request).await;
        let stored = stored.map_err(ExecutionError)?;
        let name = stored["file"]["name"].as_str();
        Ok(name.map_or(file.filename, str::to_owned))
    }

    async fn render_manim(
        &self,
        scene: ManimScene<'_>,
        session_id: &str,
        bearer: Option<&str>,
    ) -> Result<ManimRender, ExecutionError> {
        let body = json!({
            "code": scene.code,
            "scene": scene.scene,
            "quality": scene.quality,
            "output_format": scene.output_format,
            "session_id": session_id,
        });
        let accepted = self.post("/manim/render", body, bearer).await?;
        let session_id =
            optional_text(&accepted, "session_id").unwrap_or_else(|| session_id.to_owned());
        let Some(job_id) = optional_text(&accepted, "job_id") else {
            let error = "no job id returned".to_owned();
            return Ok(failed_render(scene.scene, "failed", session_id, error));
        };
        let Some(job) = self.finished_job(&job_id, bearer).await? else {
            let error = format!("render did not finish within {}s", POLL_BUDGET.as_secs());
            return Ok(failed_render(scene.scene, "timeout", session_id, error));
        };
        let status = text(&job, "status");
        let artifacts = artifact_names(&job);
        Ok(ManimRender {
            ok: status == "succeeded" && !artifacts.is_empty(),
            scene: scene.scene.to_owned(),
            status,
            artifacts,
            session_id,
            error: present(&job, "error"),
            stdout: text(&job, "stdout"),
            stderr: text(&job, "stderr"),
        })
    }
}
