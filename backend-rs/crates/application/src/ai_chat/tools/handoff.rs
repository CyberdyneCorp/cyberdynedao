//! Tools that hand a visitor over to people.

use chrono::Utc;
use cyberdyne_domain::ai_chat::toolbox::ToolFailure;
use cyberdyne_domain::leads::{Ask, AskChannel, AskDraft};
use serde_json::json;
use uuid::Uuid;

use super::TutorTools;
use crate::ai_chat::tooling::{Arguments, ToolOutcome, refusal};

impl TutorTools {
    pub(super) async fn handoff_tool(
        &self,
        tool: &str,
        arguments: &Arguments,
    ) -> Option<ToolOutcome> {
        Some(match tool {
            "create_ask_for_handoff" => self.create_ask(arguments).await,
            "capture_project_idea" => self.capture_project_idea(arguments).await,
            _ => return None,
        })
    }

    /// The name and email given, or what is known about the signed-in user.
    fn identity(&self, arguments: &Arguments) -> Result<(String, String), ToolFailure> {
        let user = self.user.as_ref();
        let known_name = user.map(|user| user.display_name().unwrap_or_default());
        let known_email = user.and_then(|user| user.email.clone());
        let given_or = |field, known: Option<String>| {
            let text = match arguments.optional_text(field)? {
                Some(given) => given.to_owned(),
                None => match known {
                    Some(known) => known,
                    None => arguments.text(field)?.to_owned(),
                },
            };
            Ok::<_, ToolFailure>(text.trim().to_owned())
        };
        Ok((
            given_or("name", known_name)?,
            given_or("email", known_email)?,
        ))
    }

    async fn submit(
        &self,
        (name, email): (String, String),
        body: String,
        product_slug: Option<String>,
    ) -> Result<Uuid, ToolFailure> {
        let draft = AskDraft {
            channel: AskChannel::ChatAgentHandoff,
            name,
            email,
            body,
            product_slug,
            source_url: None,
        };
        let ask = Ask::new(draft, Utc::now());
        self.services.handoffs.submit(&ask).await?;
        Ok(ask.id)
    }

    async fn create_ask(&self, arguments: &Arguments) -> ToolOutcome {
        let identity = self.identity(arguments)?;
        let body = arguments.text("body")?.trim();
        if identity.0.is_empty() || identity.1.is_empty() || body.is_empty() {
            return refusal("missing_required_fields");
        }
        let product = arguments.optional_text("product_slug")?.map(str::to_owned);
        let ask_id = self.submit(identity, body.to_owned(), product).await?;
        Ok(json!({"ok": true, "ask_id": ask_id}))
    }

    /// The fields become one readable text, which is what the team's list of asks shows.
    async fn capture_project_idea(&self, arguments: &Arguments) -> ToolOutcome {
        let identity = self.identity(arguments)?;
        let title = arguments.text("project_title")?.trim();
        let description = arguments.text("description")?.trim();
        let required = [&identity.0, &identity.1, title, description];
        if required.iter().any(|field| field.is_empty()) {
            return refusal("missing_required_fields");
        }
        let optional = |name| -> Result<Option<&str>, ToolFailure> {
            let text = arguments.optional_text(name)?.map(str::trim);
            Ok(text.filter(|text| !text.is_empty()))
        };
        let scope = arguments.optional_text("scope")?.unwrap_or("unknown");
        let budget = optional("budget_range")?;
        let timeline = optional("timeline")?;
        let domain = optional("domain")?;

        let mut body = format!("# {title}\n\n{description}\n\n- **Scope:** {scope}");
        for (label, value) in [
            ("Budget", budget),
            ("Timeline", timeline),
            ("Domain", domain),
        ] {
            if let Some(value) = value {
                body.push_str(&format!("\n- **{label}:** {value}"));
            }
        }
        let ask_id = self.submit(identity, body, None).await?;
        Ok(json!({
            "ok": true,
            "ask_id": ask_id,
            "captured": {
                "project_title": title,
                "scope": scope,
                "budget_range": budget,
                "timeline": timeline,
                "domain": domain,
            },
        }))
    }
}
