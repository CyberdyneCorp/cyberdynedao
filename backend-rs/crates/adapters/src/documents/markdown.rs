//! The part of Markdown that assistants write: headings, lists, paragraphs, and bold, italic
//! and code text. Anything else is a plain paragraph.

use super::fonts::Font;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// Levels 1 to 4.
    Heading(usize, String),
    Bullet(String),
    /// With its number in the list.
    Numbered(usize, String),
    Paragraph(String),
    Gap,
}

pub fn blocks(markdown: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    for line in markdown.lines() {
        let block = block(line.trim_end(), blocks.last());
        blocks.push(block);
    }
    blocks
}

fn block(line: &str, previous: Option<&Block>) -> Block {
    let item = line.trim_start();
    if item.is_empty() {
        return Block::Gap;
    }
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    if (1..=6).contains(&hashes)
        && let Some(text) = after_space(&line[hashes..])
    {
        return Block::Heading(hashes.min(4), text.to_owned());
    }
    if let Some(text) = item.strip_prefix(['-', '*']).and_then(after_space) {
        return Block::Bullet(text.to_owned());
    }
    if let Some(text) = numbered(item) {
        // Lists are numbered anew, whatever the numbers written.
        let number = match previous {
            Some(Block::Numbered(number, _)) => number + 1,
            _ => 1,
        };
        return Block::Numbered(number, text.to_owned());
    }
    Block::Paragraph(line.to_owned())
}

fn numbered(item: &str) -> Option<&str> {
    let rest = item.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() == item.len() {
        return None;
    }
    rest.strip_prefix(['.', ')']).and_then(after_space)
}

fn after_space(text: &str) -> Option<&str> {
    let trimmed = text.trim_start();
    (trimmed.len() < text.len()).then_some(trimmed)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
}

impl Style {
    pub fn font(self) -> Font {
        match (self.code, self.bold, self.italic) {
            (true, ..) => Font::Code,
            (_, true, true) => Font::BoldItalic,
            (_, true, false) => Font::Bold,
            (_, false, true) => Font::Italic,
            _ => Font::Regular,
        }
    }
}

/// Splits text at its marks. A mark that is never closed is text.
pub fn spans(text: &str, style: Style) -> Vec<(Style, String)> {
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(letter) = rest.chars().next() {
        if let Some(marked) = marked(rest, style) {
            if !plain.is_empty() {
                spans.push((style, std::mem::take(&mut plain)));
            }
            spans.extend(self::spans(marked.text, marked.style));
            rest = marked.after;
        } else {
            plain.push(letter);
            rest = &rest[letter.len_utf8()..];
        }
    }
    if !plain.is_empty() {
        spans.push((style, plain));
    }
    spans
}

struct Marked<'a> {
    text: &'a str,
    style: Style,
    after: &'a str,
}

/// The marked text that `text` starts with, if it does.
fn marked(text: &str, style: Style) -> Option<Marked<'_>> {
    if style.code {
        return None;
    }
    let marks = [
        (
            "**",
            Style {
                bold: true,
                ..style
            },
        ),
        (
            "*",
            Style {
                italic: true,
                ..style
            },
        ),
        (
            "`",
            Style {
                code: true,
                ..style
            },
        ),
    ];
    marks.into_iter().find_map(|(mark, style)| {
        let inner = text.strip_prefix(mark)?;
        let end = closing(inner, mark)?;
        Some(Marked {
            text: &inner[..end],
            style,
            after: &inner[end + mark.len()..],
        })
    })
}

/// Where `mark` closes a text that is not empty. A single star is not half of a double one.
fn closing(inner: &str, mark: &str) -> Option<usize> {
    if mark == "*" && inner.starts_with('*') {
        return None;
    }
    inner
        .match_indices(mark)
        .map(|(position, _)| position)
        .filter(|position| *position > 0)
        .find(|position| {
            mark != "*"
                || (!inner[..*position].ends_with('*') && !inner[position + 1..].starts_with('*'))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_become_blocks() {
        let text = |text: &str| text.to_owned();
        assert_eq!(
            blocks("# A\n\n###### B\n#C\n- one\n* two\n7. x\n9) y\nplain\n3. z\n-no\n"),
            [
                Block::Heading(1, text("A")),
                Block::Gap,
                Block::Heading(4, text("B")),
                Block::Paragraph(text("#C")),
                Block::Bullet(text("one")),
                Block::Bullet(text("two")),
                Block::Numbered(1, text("x")),
                Block::Numbered(2, text("y")),
                Block::Paragraph(text("plain")),
                Block::Numbered(1, text("z")),
                Block::Paragraph(text("-no")),
            ]
        );
    }

    #[test]
    fn marks_style_the_text_between_them() {
        let read = |text: &str| -> Vec<(Font, String)> {
            spans(text, Style::default())
                .into_iter()
                .map(|(style, text)| (style.font(), text))
                .collect()
        };
        let span = |font, text: &str| (font, text.to_owned());
        assert_eq!(
            read("a **b * c** `*d*` *e*"),
            [
                span(Font::Regular, "a "),
                span(Font::Bold, "b * c"),
                span(Font::Regular, " "),
                span(Font::Code, "*d*"),
                span(Font::Regular, " "),
                span(Font::Italic, "e"),
            ]
        );
        assert_eq!(
            read("**x *y* z**"),
            [
                span(Font::Bold, "x "),
                span(Font::BoldItalic, "y"),
                span(Font::Bold, " z"),
            ]
        );
        assert_eq!(read("2 * 3 ** 4 `"), [span(Font::Regular, "2 * 3 ** 4 `")]);
    }
}
