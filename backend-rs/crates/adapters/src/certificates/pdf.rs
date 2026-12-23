use cyberdyne_domain::certificates::CertificateDocument;
use pdf_writer::{Content, Name, Pdf, Rect, Ref, Str};

use super::fonts::{HELVETICA, HELVETICA_BOLD, SYMBOL, WIN_ANSI_EXTRA, ZAPF_DINGBATS};

const MM: f32 = 72.0 / 25.4;
/// A4, landscape.
const WIDTH: f32 = 297.0 * MM;
const HEIGHT: f32 = 210.0 * MM;
const MARGIN: f32 = 12.0 * MM;

const ACCENT: u32 = 0x003B_82F6;
const INK: u32 = 0x000F_172A;
const MUTED: u32 = 0x0064_748B;

/// Shown for characters no standard font has: a filled square of ZapfDingbats.
const UNKNOWN: (u8, u16) = (b'n', 761);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Font {
    Regular,
    Bold,
    Symbol,
    Dingbats,
}

impl Font {
    const ALL: [Self; 4] = [Self::Regular, Self::Bold, Self::Symbol, Self::Dingbats];

    fn resource(self) -> Name<'static> {
        Name(match self {
            Self::Regular => b"F1",
            Self::Bold => b"F2",
            Self::Symbol => b"F3",
            Self::Dingbats => b"F4",
        })
    }

    /// One of the fonts every PDF reader has, so that none is embedded.
    fn base(self) -> Name<'static> {
        Name(match self {
            Self::Regular => b"Helvetica",
            Self::Bold => b"Helvetica-Bold",
            Self::Symbol => b"Symbol",
            Self::Dingbats => b"ZapfDingbats",
        })
    }
}

struct Line<'a> {
    text: &'a str,
    font: Font,
    size: f32,
    color: u32,
    /// Of the baseline, from the bottom of the page.
    height: f32,
}

/// Characters of one font, in that font's encoding.
struct Run {
    font: Font,
    codes: Vec<u8>,
}

/// A single page certificate of completion.
pub fn render(certificate: &CertificateDocument) -> Vec<u8> {
    let learner = certificate.user_id.to_string();
    let issued = format!("Issued {}", certificate.issued_at.format("%Y-%m-%d"));
    let id = format!("Certificate ID: {}", certificate.certificate_id);
    let verify = format!("Verify at: {}", certificate.verify_url);
    let line = |text, font, size, color, height| Line {
        text,
        font,
        size,
        color,
        height,
    };
    let below_top = |distance: f32| HEIGHT - distance * MM;
    let (regular, bold) = (Font::Regular, Font::Bold);
    page(&[
        line("CYBERDYNE ACADEMY", regular, 14.0, MUTED, below_top(45.0)),
        line(
            "Certificate of Completion",
            bold,
            34.0,
            INK,
            below_top(70.0),
        ),
        line(
            "This certifies that learner",
            regular,
            16.0,
            MUTED,
            below_top(92.0),
        ),
        line(&learner, bold, 22.0, INK, below_top(106.0)),
        line(
            "has successfully completed",
            regular,
            16.0,
            MUTED,
            below_top(124.0),
        ),
        line(&certificate.subject, bold, 24.0, ACCENT, below_top(140.0)),
        line(&issued, regular, 12.0, MUTED, below_top(158.0)),
        line(&id, regular, 9.0, MUTED, 22.0 * MM),
        line(&verify, regular, 9.0, MUTED, 17.0 * MM),
    ])
}

fn page(lines: &[Line]) -> Vec<u8> {
    let [catalog, pages, page, contents] = [1, 2, 3, 4].map(Ref::new);
    let font_refs = [5, 6, 7, 8].map(Ref::new);

    let mut content = Content::new();
    let [red, green, blue] = rgb(ACCENT);
    content
        .set_stroke_rgb(red, green, blue)
        .set_line_width(3.0)
        .rect(MARGIN, MARGIN, WIDTH - 2.0 * MARGIN, HEIGHT - 2.0 * MARGIN)
        .stroke();
    for line in lines {
        draw_centred(&mut content, line);
    }

    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(pages);
    pdf.pages(pages).kids([page]).count(1);
    let mut leaf = pdf.page(page);
    leaf.parent(pages)
        .media_box(Rect::new(0.0, 0.0, WIDTH, HEIGHT))
        .contents(contents);
    let mut resources = leaf.resources();
    let mut fonts = resources.fonts();
    for (font, reference) in Font::ALL.into_iter().zip(font_refs) {
        fonts.pair(font.resource(), reference);
    }
    drop(fonts);
    drop(resources);
    drop(leaf);
    for (font, reference) in Font::ALL.into_iter().zip(font_refs) {
        let mut written = pdf.type1_font(reference);
        written.base_font(font.base());
        if matches!(font, Font::Regular | Font::Bold) {
            written.encoding_predefined(Name(b"WinAnsiEncoding"));
        }
    }
    pdf.stream(contents, &content.finish());
    pdf.finish()
}

fn draw_centred(content: &mut Content, line: &Line) {
    let (runs, width) = encode(line.text, line.font);
    let left = (WIDTH - width * line.size / 1000.0) / 2.0;
    let [red, green, blue] = rgb(line.color);
    content
        .set_fill_rgb(red, green, blue)
        .begin_text()
        .next_line(left, line.height);
    for run in &runs {
        content
            .set_font(run.font.resource(), line.size)
            .show(Str(&run.codes));
    }
    content.end_text();
}

fn rgb(color: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((color >> shift) & 0xFF) as f32 / 255.0)
}

/// Splits text into runs, and measures it in thousandths of the font size.
fn encode(text: &str, font: Font) -> (Vec<Run>, f32) {
    let mut runs: Vec<Run> = Vec::new();
    let mut width = 0;
    for character in text.chars() {
        let (font, code, advance) = glyph(character, font);
        width += u32::from(advance);
        match runs.last_mut().filter(|run| run.font == font) {
            Some(run) => run.codes.push(code),
            None => runs.push(Run {
                font,
                codes: vec![code],
            }),
        }
    }
    (runs, width as f32)
}

/// The standard fonts are tried in turn: the text's own, Symbol, then ZapfDingbats.
fn glyph(character: char, font: Font) -> (Font, u8, u16) {
    let widths = match font {
        Font::Bold => &HELVETICA_BOLD,
        _ => &HELVETICA,
    };
    if let Some(code) = win_ansi(character) {
        return (font, code, widths[usize::from(code) - 32]);
    }
    let find = |table: &[(char, u8, u16)]| {
        let index = table.binary_search_by_key(&character, |entry| entry.0);
        index.ok().map(|index| (table[index].1, table[index].2))
    };
    if let Some((code, width)) = find(&SYMBOL) {
        return (Font::Symbol, code, width);
    }
    let (code, width) = find(&ZAPF_DINGBATS).unwrap_or(UNKNOWN);
    (Font::Dingbats, code, width)
}

fn win_ansi(character: char) -> Option<u8> {
    match character {
        ' '..='~' | '\u{a1}'..='\u{ff}' => u8::try_from(u32::from(character)).ok(),
        _ => WIN_ANSI_EXTRA
            .iter()
            .find(|entry| entry.0 == character)
            .map(|entry| entry.1),
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use uuid::Uuid;

    use super::*;

    fn document(subject: &str) -> CertificateDocument {
        CertificateDocument {
            certificate_id: Uuid::from_u128(1),
            user_id: Uuid::from_u128(2),
            issued_at: DateTime::from_timestamp(1_800_000_000, 0).unwrap(),
            subject: subject.to_owned(),
            verify_url: "https://example.test/verify".to_owned(),
        }
    }

    fn contains(pdf: &[u8], text: &str) -> bool {
        pdf.windows(text.len()).any(|part| part == text.as_bytes())
    }

    #[test]
    fn prints_everything_on_one_page() {
        let pdf = render(&document("Robotics (Basics)"));
        assert!(pdf.starts_with(b"%PDF-"));
        for text in [
            "Certificate of Completion",
            "Issued 2027-01-15",
            "00000000-0000-0000-0000-000000000002",
            "Certificate ID: 00000000-0000-0000-0000-000000000001",
            "Verify at: https://example.test/verify",
        ] {
            assert!(contains(&pdf, text), "{text}");
        }
    }

    #[test]
    fn titles_differ() {
        assert_ne!(render(&document("One")), render(&document("Two")));
    }

    #[test]
    fn characters_fall_back_to_the_symbol_fonts() {
        let (runs, width) = encode("ã–β日", Font::Bold);
        let codes: Vec<_> = runs.iter().map(|run| run.codes.as_slice()).collect();
        assert_eq!(codes, [&[0xE3, 150][..], b"b", b"n"]);
        assert_eq!(width, 556.0 + 556.0 + 549.0 + 761.0);
    }

    #[test]
    fn fallback_tables_are_sorted_for_searching() {
        for table in [&SYMBOL[..], &ZAPF_DINGBATS[..]] {
            assert!(table.is_sorted_by_key(|entry| entry.0));
        }
    }
}
