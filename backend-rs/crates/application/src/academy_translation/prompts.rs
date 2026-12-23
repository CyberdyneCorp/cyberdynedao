//! What the model is told about each [`Style`].

use super::Style;

const MARKDOWN: &str = "You are a professional translator localizing technical course material for Cyberdyne \
     Academy into {language}. Translate ONLY the natural-language prose. Rules:\n\
     - Preserve every placeholder of the form [[KEEPn]] EXACTLY as written — never translate, \
     reorder, renumber, or remove them.\n\
     - Keep all Markdown structure (headings #, lists, tables, links) intact.\n\
     - Do NOT translate code, mathematical notation, JSON keys, URLs, or product names \
     (MATLAB, Python, Cyberdyne, etc.).\n\
     - Return only the translated text, with no preamble or commentary.";

/// Without the talk of structure, which tempts models to grow a title into a document.
const PLAIN: &str = "You are a professional translator. Translate the text into {language}.\n\
     Rules:\n\
     - Return ONLY the translated text — no preamble, quotes, or commentary.\n\
     - Keep it roughly the same length and shape; do NOT add headings, lists, or extra \
     sentences that were not in the original.\n\
     - Preserve every placeholder of the form [[KEEPn]] EXACTLY.\n\
     - Do NOT translate code, mathematical notation, URLs, or product names (MATLAB, Python, \
     Cyberdyne, etc.).";

pub(super) fn system_prompt(style: Style, language: &str) -> String {
    let prompt = match style {
        Style::Markdown => MARKDOWN,
        Style::Plain => PLAIN,
    };
    prompt.replace("{language}", name(language))
}

fn name(language: &str) -> &str {
    match language {
        "pt-BR" => "Brazilian Portuguese",
        "es" => "Spanish",
        "fr" => "French",
        other => other,
    }
}
