use async_trait::async_trait;
use cyberdyne_domain::code_execution::{
    Diagnostic, ExecutionError, MatlabCheck, MatlabCodegen, MatlabEngine, MatlabRun, MatlabSource,
};
use cyberdyne_domain::python_json::to_str;
use reqwest::Client;
use serde_json::{Value, json};

use crate::web::{Backend, is_truthy, items, optional_text, text};

pub struct MatlabClient(Backend);

impl MatlabClient {
    pub fn new(http: Client, base_url: &str) -> Self {
        Self(Backend::new("matlab", base_url, http))
    }

    async fn post(
        &self,
        path: &str,
        input: MatlabSource<'_>,
        option: Option<(&str, Value)>,
    ) -> Result<Value, ExecutionError> {
        let mut body = json!({"source": input.source, "session_id": input.session_id});
        if let Some((name, value)) = option {
            body[name] = value;
        }
        let answer = self.0.post(path, &body, input.bearer).await;
        answer.map_err(ExecutionError)
    }
}

fn run_from(body: &Value, session_id: &str) -> MatlabRun {
    MatlabRun {
        ok: is_truthy(&body["ok"]),
        stdout: text(body, "stdout"),
        stderr: text(body, "stderr"),
        artifacts: items(&body["artifacts"]).iter().map(to_str).collect(),
        session_id: session_id.to_owned(),
        timed_out: is_truthy(&body["timed_out"]),
    }
}

fn diagnostics_from(body: &Value) -> Vec<Diagnostic> {
    items(&body["diagnostics"])
        .iter()
        .filter(|diagnostic| diagnostic.is_object())
        .map(|diagnostic| Diagnostic {
            severity: optional_text(diagnostic, "severity").unwrap_or_else(|| "error".to_owned()),
            message: text(diagnostic, "message"),
            line: diagnostic["line"].as_i64(),
            col: diagnostic["col"].as_i64(),
        })
        .collect()
}

#[async_trait]
impl MatlabEngine for MatlabClient {
    async fn run(&self, input: MatlabSource<'_>) -> Result<MatlabRun, ExecutionError> {
        let stateful = Some(("stateful", json!(true)));
        let body = self.post("/v1/repl", input, stateful).await?;
        Ok(run_from(&body, input.session_id))
    }

    async fn plot(&self, input: MatlabSource<'_>) -> Result<MatlabRun, ExecutionError> {
        let format = Some(("format", json!("png")));
        let body = self.post("/v1/plot", input, format).await?;
        Ok(run_from(&body, input.session_id))
    }

    async fn check(&self, input: MatlabSource<'_>) -> Result<MatlabCheck, ExecutionError> {
        let body = self.post("/v1/check", input, None).await?;
        Ok(MatlabCheck {
            ok: is_truthy(&body["ok"]),
            diagnostics: diagnostics_from(&body),
            stdout: text(&body, "stdout"),
            stderr: text(&body, "stderr"),
        })
    }

    async fn codegen(
        &self,
        input: MatlabSource<'_>,
        target: &str,
    ) -> Result<MatlabCodegen, ExecutionError> {
        let path = format!("/v1/codegen/{target}");
        let body = self.post(&path, input, None).await?;
        Ok(MatlabCodegen {
            ok: is_truthy(&body["ok"]),
            language: optional_text(&body, "language").unwrap_or_else(|| target.to_owned()),
            code: text(&body, "code"),
            diagnostics: diagnostics_from(&body),
            stderr: text(&body, "stderr"),
        })
    }
}
