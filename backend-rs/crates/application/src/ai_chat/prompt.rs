//! What is added to an assistant's instructions for one turn.

use cyberdyne_domain::ai_chat::attachments::IngestedAttachment;
use cyberdyne_domain::auth_identity::UserProfile;

fn filled(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|text| !text.is_empty())
}

/// Who the assistant is talking to, so that it does not ask for what is already known. Empty
/// for anonymous visitors.
pub fn user_context(profile: Option<&UserProfile>) -> String {
    let Some(profile) = profile else {
        return String::new();
    };
    let mut lines = vec![
        String::new(),
        "# Current user (authenticated — do not ask for what's already here)".to_owned(),
    ];
    if let Some(email) = filled(&profile.email) {
        let verified = if profile.is_email_verified {
            "verified"
        } else {
            "unverified"
        };
        lines.push(format!("  - email: {email} ({verified})"));
    }
    if let Some(wallet) = filled(&profile.wallet_address) {
        lines.push(format!("  - wallet: {wallet}"));
    }
    if let Some(organization) = filled(&profile.organization_id) {
        lines.push(format!("  - organization_id: {organization}"));
    }
    if let Some(name) = filled(&profile.display_name()) {
        lines.push(format!("  - address them as: {name}"));
    }
    lines.push(
        "When they propose a project or ask to be contacted, reuse the email above in \
         capture_project_idea / create_ask_for_handoff — confirm it back in plain text first, \
         but don't ask them to re-type it."
            .to_owned(),
    );
    lines.join("\n")
}

/// Files already in the user's `python_exec` workspace.
pub fn workspace_files(filenames: &[&str]) -> String {
    if filenames.is_empty() {
        return String::new();
    }
    format!(
        "\n\n# Attached files (already in your python_exec workspace)\n\
         The user attached: {}. Read them directly by filename with python_exec \
         (e.g. open('name.txt') or pd.read_csv('name.csv')) and analyze / plot / summarize as \
         asked. Don't ask them to paste the contents — you can read the files yourself.",
        filenames.join(", ")
    )
}

/// The contents of uploaded files.
pub fn uploaded_files(files: &[IngestedAttachment]) -> String {
    if files.is_empty() {
        return String::new();
    }
    let mut block = "\n\n# Attached files (contents)\n\
        The user attached the following file(s). Answer grounded in their contents below; do not \
        ask the user to paste the text — it is here."
        .to_owned();
    for file in files {
        let reference = &file.reference;
        block.push_str(&format!(
            "\n\n## {} ({})\n{}",
            reference.filename, reference.content_type, file.text
        ));
    }
    block
}
