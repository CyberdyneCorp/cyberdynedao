//! Breaks blocks into lines and lines into the pages of a PDF file.

use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str, TextStr};

use super::fonts::{self, Font};
use super::markdown::{Block, Style, blocks, spans};

/// A4, in points.
const PAGE_WIDTH: f32 = 595.276;
const PAGE_HEIGHT: f32 = 841.89;
/// Two centimeters, and a little padding.
const MARGIN: f32 = 62.693;
const LIST_INDENT: f32 = 18.0;
const LIST_MARK_SIZE: f32 = 12.0;
const GAP: f32 = 5.669;
const BULLET: &str = "\u{2022}";

/// How a paragraph is set.
#[derive(Clone, Copy)]
struct Look {
    size: f32,
    /// Distance between lines.
    leading: f32,
    before: f32,
    after: f32,
    style: Style,
    centered: bool,
}

const BOLD: Style = Style {
    bold: true,
    italic: false,
    code: false,
};
const BOLD_ITALIC: Style = Style {
    bold: true,
    italic: true,
    code: false,
};

const fn look(size: f32, leading: f32, before: f32, after: f32, style: Style) -> Look {
    Look {
        size,
        leading,
        before,
        after,
        style,
        centered: false,
    }
}

const TITLE: Look = Look {
    centered: true,
    ..look(18.0, 22.0, 0.0, 17.339, BOLD)
};
const HEADINGS: [Look; 4] = [
    look(18.0, 22.0, 0.0, 6.0, BOLD),
    look(14.0, 18.0, 12.0, 6.0, BOLD),
    look(12.0, 14.0, 12.0, 6.0, BOLD_ITALIC),
    look(10.0, 12.0, 10.0, 4.0, BOLD_ITALIC),
];
const BODY: Look = look(
    11.0,
    15.0,
    6.0,
    0.0,
    Style {
        bold: false,
        italic: false,
        code: false,
    },
);

/// Text in one font, already encoded.
#[derive(Clone)]
struct Piece {
    font: Font,
    codes: Vec<u8>,
    /// In thousandths of the font size.
    width: u32,
}

impl Piece {
    fn add(pieces: &mut Vec<Piece>, font: Font, letter: char) {
        let (font, glyph) = font.glyph(letter);
        let width = u32::from(glyph.width);
        match pieces.last_mut().filter(|piece| piece.font == font) {
            Some(piece) => {
                piece.codes.push(glyph.code);
                piece.width += width;
            }
            None => pieces.push(Piece {
                font,
                codes: vec![glyph.code],
                width,
            }),
        }
    }
}

type Line = Vec<Piece>;

fn width(pieces: &[Piece]) -> u32 {
    pieces.iter().map(|piece| piece.width).sum()
}

/// Wraps text at spaces; a word wider than a line is cut.
fn wrap(text: &str, look: Look, available: f32) -> Vec<Line> {
    let limit = (available / look.size * 1000.0) as u32;
    let mut lines: Vec<Line> = Vec::new();
    let mut line = Line::new();
    let mut word = Line::new();
    // The font of the space before the word, if there is one.
    let mut space = None;
    let mut place = |word: &mut Line, space: &mut Option<Font>, lines: &mut Vec<Line>| {
        if word.is_empty() {
            return;
        }
        let mut wider = line.clone();
        if let Some(font) = space.take().filter(|_| !line.is_empty()) {
            Piece::add(&mut wider, font, ' ');
        }
        wider.append(&mut word.clone());
        if line.is_empty() || width(&wider) <= limit {
            line = wider;
        } else {
            lines.push(std::mem::take(&mut line));
            line.append(word);
        }
        word.clear();
        if width(&line) > limit {
            lines.push(std::mem::take(&mut line));
        }
    };
    for (style, text) in spans(text, look.style) {
        let font = style.font();
        for letter in text.chars() {
            if letter.is_whitespace() {
                place(&mut word, &mut space, &mut lines);
                space = Some(font);
                continue;
            }
            let mut wider = word.clone();
            Piece::add(&mut wider, font, letter);
            if width(&wider) > limit {
                place(&mut word, &mut space, &mut lines);
            }
            Piece::add(&mut word, font, letter);
        }
    }
    place(&mut word, &mut space, &mut lines);
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Fills pages from top to bottom.
struct Pages {
    finished: Vec<Vec<u8>>,
    current: Content,
    /// Free height left on the current page, counted from the bottom margin.
    left: f32,
    /// Space owed after the last paragraph; the next one's own may absorb it.
    after: f32,
}

const COLUMN_HEIGHT: f32 = PAGE_HEIGHT - 2.0 * MARGIN;

impl Pages {
    fn new() -> Self {
        Self {
            finished: Vec::new(),
            current: Content::new(),
            left: COLUMN_HEIGHT,
            after: 0.0,
        }
    }

    fn turn(&mut self) {
        let page = std::mem::replace(&mut self.current, Content::new());
        self.finished.push(page.finish().to_vec());
        self.left = COLUMN_HEIGHT;
    }

    /// Spaces at the top of a page are dropped.
    fn skip(&mut self, height: f32) {
        if self.left < COLUMN_HEIGHT {
            self.left -= height;
        }
    }

    fn paragraph(&mut self, text: &str, look: Look, mark: Option<&str>) {
        let indent = if mark.is_some() { LIST_INDENT } else { 0.0 };
        let available = PAGE_WIDTH - 2.0 * MARGIN - indent;
        self.skip(look.before.max(self.after));
        self.after = look.after;
        let mut mark = mark;
        let lines = wrap(text, look, available);
        // An item without text still shows its mark.
        let lines = if lines.is_empty() {
            vec![Line::new()]
        } else {
            lines
        };
        for line in lines {
            if self.left < look.leading {
                self.turn();
            }
            let y = MARGIN + self.left - look.size;
            let slack = available - width(&line) as f32 * look.size / 1000.0;
            let shift = if look.centered { slack / 2.0 } else { 0.0 };
            if let Some(mark) = mark.take() {
                let mark = wrap(mark, BODY, available).concat();
                self.write(&mark, LIST_MARK_SIZE, MARGIN, y);
            }
            self.write(&line, look.size, MARGIN + indent + shift, y);
            self.left -= look.leading;
        }
    }

    fn write(&mut self, line: &[Piece], size: f32, x: f32, y: f32) {
        self.current.begin_text();
        self.current.next_line(x, y);
        for piece in line {
            self.current
                .set_font(Name(piece.font.postscript_name().as_bytes()), size);
            self.current.show(Str(&piece.codes));
        }
        self.current.end_text();
    }

    fn block(&mut self, block: &Block) {
        match block {
            Block::Heading(level, text) => {
                self.paragraph(text, HEADINGS[level.saturating_sub(1).min(3)], None);
            }
            Block::Bullet(text) => self.paragraph(text, BODY, Some(BULLET)),
            Block::Numbered(number, text) => {
                self.paragraph(text, BODY, Some(&number.to_string()));
            }
            Block::Paragraph(text) => self.paragraph(text, BODY, None),
            Block::Gap => self.skip(GAP),
        }
    }

    fn finish(mut self) -> Vec<Vec<u8>> {
        self.turn();
        self.finished
    }
}

pub fn render(markdown: &str, title: Option<&str>) -> Vec<u8> {
    let title = title.filter(|title| !title.is_empty());
    let mut pages = Pages::new();
    if let Some(title) = title {
        pages.paragraph(title, TITLE, None);
    }
    for block in blocks(markdown) {
        pages.block(&block);
    }
    assemble(title.unwrap_or("Document"), &pages.finish())
}

/// Writes the file: catalog, page tree, document facts, fonts, then each page and its content.
fn assemble(title: &str, pages: &[Vec<u8>]) -> Vec<u8> {
    const CATALOG: Ref = Ref::new(1);
    const TREE: Ref = Ref::new(2);
    const FACTS: Ref = Ref::new(3);
    let font_id = |index: usize| Ref::new(4 + index as i32);
    let page_id = |index: usize| Ref::new((4 + fonts::ALL.len() + 2 * index) as i32);

    let mut pdf = Pdf::new();
    pdf.catalog(CATALOG).pages(TREE);
    pdf.document_info(FACTS).title(TextStr(title));
    pdf.pages(TREE)
        .kids((0..pages.len()).map(page_id))
        .count(pages.len() as i32);
    for (index, font) in fonts::ALL.into_iter().enumerate() {
        let mut written = pdf.type1_font(font_id(index));
        written.base_font(Name(font.postscript_name().as_bytes()));
        if font.is_text() {
            written.encoding_predefined(Name(b"WinAnsiEncoding"));
        }
    }
    for (index, content) in pages.iter().enumerate() {
        let id = page_id(index);
        let content_id = Ref::new(id.get() + 1);
        let mut page = pdf.page(id);
        page.media_box(Rect::new(0.0, 0.0, PAGE_WIDTH, PAGE_HEIGHT))
            .parent(TREE)
            .contents(content_id);
        let mut resources = page.resources();
        let mut listed = resources.fonts();
        for (index, font) in fonts::ALL.into_iter().enumerate() {
            listed.pair(Name(font.postscript_name().as_bytes()), font_id(index));
        }
        listed.finish();
        resources.finish();
        page.finish();
        pdf.stream(content_id, content);
    }
    pdf.finish()
}
