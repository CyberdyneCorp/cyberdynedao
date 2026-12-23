//! Keeps code and mathematics out of the hands of the model that translates the prose.

use std::sync::LazyLock;

use regex::{Captures, Regex};

/// Models cut long answers short, and lose the placeholders at the end.
pub const MAX_SEGMENT_CHARS: usize = 6000;

const PARAGRAPH: &str = "\n\n";

/// What must come back as it was. Earlier patterns win.
static PROTECTED: LazyLock<[Regex; 5]> = LazyLock::new(|| {
    [
        r"(?s)\[\[keep\]\].*?\[\[/keep\]\]", // marked by authors, as in language courses
        r"(?s)```.*?```",
        r"(?s)\$\$.*?\$\$",
        r"`[^`\n]+`",
        r"\$[^$\n]+\$",
    ]
    .map(|pattern| Regex::new(pattern).unwrap_or_else(|error| unreachable!("{error}")))
});

/// Markdown whose code and mathematics are replaced by placeholders.
pub struct Masked {
    pub text: String,
    originals: Vec<String>,
}

fn placeholder(index: usize) -> String {
    format!("[[KEEP{index}]]")
}

impl Masked {
    pub fn new(markdown: &str) -> Self {
        let mut text = markdown.to_owned();
        let mut originals = Vec::new();
        for pattern in &*PROTECTED {
            let hide = |found: &Captures<'_>| {
                originals.push(found[0].to_owned());
                placeholder(originals.len() - 1)
            };
            text = pattern.replace_all(&text, hide).into_owned();
        }
        Self { text, originals }
    }

    pub fn placeholders(&self) -> Vec<String> {
        (0..self.originals.len()).map(placeholder).collect()
    }

    /// Later originals may contain earlier placeholders, so the last go back first.
    pub fn restore(&self, translated: &str) -> String {
        let originals = self.originals.iter().enumerate().rev();
        originals.fold(translated.to_owned(), |text, (index, original)| {
            text.replace(&placeholder(index), original)
        })
    }
}

/// Splits between paragraphs into pieces of at most `limit` characters. A longer paragraph
/// stays whole.
pub fn segments(text: &str, limit: usize) -> Vec<String> {
    let mut segments = Vec::new();
    let mut current = String::new();
    let mut length = 0;
    for paragraph in text.split(PARAGRAPH) {
        let added = paragraph.chars().count();
        if !current.is_empty() && length + PARAGRAPH.len() + added > limit {
            segments.push(std::mem::take(&mut current));
        }
        if current.is_empty() {
            length = added;
        } else {
            current.push_str(PARAGRAPH);
            length += PARAGRAPH.len() + added;
        }
        current.push_str(paragraph);
    }
    if !current.is_empty() {
        segments.push(current);
    }
    segments
}
