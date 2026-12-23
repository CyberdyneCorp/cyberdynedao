//! Tools over the signed-in user's recorded meetings.

use cyberdyne_domain::ai_chat::toolbox::ToolFailure;
use cyberdyne_domain::meetings::MeetingsError;
use serde_json::{Value, json};

use super::TutorTools;
use crate::ai_chat::tooling::{Arguments, ToolOutcome, refusal};

fn failure(MeetingsError(reason): MeetingsError) -> ToolFailure {
    ToolFailure(reason)
}

impl TutorTools {
    pub(super) async fn meetings_tool(
        &self,
        tool: &str,
        arguments: &Arguments,
    ) -> Option<ToolOutcome> {
        Some(match tool {
            "ask_meetings" => self.ask_meetings(arguments).await,
            "list_meetings" => self.list_meetings().await,
            "get_meeting" => self.get_meeting(arguments).await,
            _ => return None,
        })
    }

    async fn ask_meetings(&self, arguments: &Arguments) -> ToolOutcome {
        let question = arguments.text("question")?;
        if question.trim().is_empty() {
            return refusal("empty_question");
        }
        let meetings = &self.services.meetings;
        let reply = meetings.ask(question, self.bearer.as_deref()).await;
        Ok(json!({ "reply": reply.map_err(failure)? }))
    }

    async fn list_meetings(&self) -> ToolOutcome {
        let meetings = self.services.meetings.list(self.bearer.as_deref()).await;
        let meetings: Vec<Value> = meetings
            .map_err(failure)?
            .iter()
            .map(|meeting| {
                json!({
                    "id": meeting.id,
                    "headline": meeting.headline,
                    "status": meeting.status,
                    "created_at": meeting.created_at,
                })
            })
            .collect();
        Ok(json!({ "meetings": meetings }))
    }

    async fn get_meeting(&self, arguments: &Arguments) -> ToolOutcome {
        let id = arguments.text("meeting_id")?;
        if id.trim().is_empty() {
            return refusal("missing_meeting_id");
        }
        let meetings = &self.services.meetings;
        let found = meetings.get(id, self.bearer.as_deref()).await;
        let Some(meeting) = found.map_err(failure)? else {
            return Ok(json!({"error": "not_found", "meeting_id": id}));
        };
        Ok(json!({
            "id": meeting.id,
            "headline": meeting.headline,
            "abstract": meeting.r#abstract,
            "bullets": meeting.bullets,
            "transcript": meeting.transcript,
            "status": meeting.status,
            "created_at": meeting.created_at,
            "word_count": meeting.word_count,
            "duration_seconds": meeting.duration_seconds,
        }))
    }
}
