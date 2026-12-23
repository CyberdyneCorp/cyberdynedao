//! The tutor's tools. Results are fed back to the model, and some are read by clients in the
//! stored transcript, so their shape is part of the API.

mod catalog;
mod handoff;
mod learner;
mod meetings;
mod workspace;

use std::sync::Arc;

use async_trait::async_trait;
use cyberdyne_domain::access::AccessReader;
use cyberdyne_domain::ai_chat::attachments::DocumentRenderer;
use cyberdyne_domain::ai_chat::llm::ToolCall;
use cyberdyne_domain::ai_chat::toolbox::{CatalogReader, HandoffDesk, LearnerRecords};
use cyberdyne_domain::auth_identity::UserProfile;
use cyberdyne_domain::code_execution::{MatlabEngine, PythonSandbox};
use cyberdyne_domain::dao_treasury::ChainReader;
use cyberdyne_domain::meetings::Meetings;
use cyberdyne_domain::python_json;
use serde_json::json;
use uuid::Uuid;

use super::tooling::{Arguments, ToolOutcome, Toolset, answer};
use crate::sources::Sources;
use workspace::Workspace;

#[derive(Clone)]
pub struct TutorServices {
    pub catalog: Arc<dyn CatalogReader>,
    pub learner: Arc<dyn LearnerRecords>,
    pub handoffs: Arc<dyn HandoffDesk>,
    pub treasury: Treasury,
    pub access: Arc<dyn AccessReader>,
    pub matlab: Arc<dyn MatlabEngine>,
    pub python: Arc<dyn PythonSandbox>,
    pub meetings: Arc<dyn Meetings>,
    pub documents: Arc<dyn DocumentRenderer>,
    pub sources: Sources,
}

/// The DAO's treasury, if there is one, and its number of token holders.
#[derive(Clone)]
pub struct Treasury {
    pub chain: Arc<dyn ChainReader>,
    pub address: Option<String>,
    pub holders: i64,
}

pub struct TutorTools {
    services: TutorServices,
    user: Option<UserProfile>,
    /// The caller's own token, for services that act on their behalf.
    bearer: Option<String>,
    workspace: Workspace,
}

impl TutorTools {
    pub fn new(
        services: TutorServices,
        conversation: Uuid,
        user: Option<UserProfile>,
        bearer: Option<String>,
    ) -> Self {
        Self {
            services,
            user,
            bearer,
            workspace: Workspace::new(conversation),
        }
    }

    /// Runs Python in the session the user uploaded files to, instead of a new one.
    pub fn use_python_session(&mut self, session_id: &str) {
        self.workspace.use_python_session(session_id);
    }

    async fn dispatch(&mut self, tool: &str, arguments: &Arguments) -> Option<ToolOutcome> {
        if let Some(outcome) = self.catalog_tool(tool, arguments).await {
            return Some(outcome);
        }
        if let Some(outcome) = self.learner_tool(tool, arguments).await {
            return Some(outcome);
        }
        if let Some(outcome) = self.workspace_tool(tool, arguments).await {
            return Some(outcome);
        }
        if let Some(outcome) = self.meetings_tool(tool, arguments).await {
            return Some(outcome);
        }
        if let Some(outcome) = self.handoff_tool(tool, arguments).await {
            return Some(outcome);
        }
        self.services.sources.run(tool, arguments).await
    }
}

#[async_trait]
impl Toolset for TutorTools {
    async fn run(&mut self, call: &ToolCall) -> String {
        let Some(arguments) = Arguments::parse(&call.arguments_json) else {
            return python_json::dumps(&json!({"error": "invalid_arguments_json"}));
        };
        answer(&call.name, self.dispatch(&call.name, &arguments).await)
    }
}
