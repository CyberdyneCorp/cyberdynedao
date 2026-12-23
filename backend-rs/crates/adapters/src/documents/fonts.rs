//! The fonts every PDF reader has, which need not be embedded: which characters they hold, and
//! how wide each is.

use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Font {
    Regular,
    Bold,
    Italic,
    BoldItalic,
    Code,
    Symbol,
    Dingbats,
}

pub const ALL: [Font; 7] = [
    Font::Regular,
    Font::Bold,
    Font::Italic,
    Font::BoldItalic,
    Font::Code,
    Font::Symbol,
    Font::Dingbats,
];

impl Font {
    pub fn postscript_name(self) -> &'static str {
        match self {
            Self::Regular => "Helvetica",
            Self::Bold => "Helvetica-Bold",
            Self::Italic => "Helvetica-Oblique",
            Self::BoldItalic => "Helvetica-BoldOblique",
            Self::Code => "Courier",
            Self::Symbol => "Symbol",
            Self::Dingbats => "ZapfDingbats",
        }
    }

    /// Symbol fonts have an encoding of their own.
    pub fn is_text(self) -> bool {
        !matches!(self, Self::Symbol | Self::Dingbats)
    }

    /// Slanted letters are as wide as upright ones.
    fn table(self) -> &'static HashMap<char, Glyph> {
        let name = match self {
            Self::Regular | Self::Italic | Self::Code => "Helvetica",
            Self::Bold | Self::BoldItalic => "Helvetica-Bold",
            Self::Symbol | Self::Dingbats => self.postscript_name(),
        };
        &TABLES[name]
    }

    fn own_glyph(self, letter: char) -> Option<Glyph> {
        let glyph = *self.table().get(&letter)?;
        Some(match self {
            Self::Code => Glyph {
                width: CODE_WIDTH,
                ..glyph
            },
            _ => glyph,
        })
    }

    /// The glyph for a letter, from a symbol font when this one lacks it. Letters that no font
    /// has, such as Chinese ones, become question marks.
    pub fn glyph(self, letter: char) -> (Font, Glyph) {
        const UNKNOWN: Glyph = Glyph {
            code: b'?',
            width: 556,
        };
        [self, Self::Symbol, Self::Dingbats]
            .into_iter()
            .find_map(|font| Some((font, font.own_glyph(letter)?)))
            .unwrap_or((self, UNKNOWN))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glyph {
    pub code: u8,
    /// In thousandths of the font size.
    pub width: u16,
}

const CODE_WIDTH: u16 = 600;

/// Each font's name, then its glyphs: character, code and width.
static TABLES: LazyLock<HashMap<&'static str, HashMap<char, Glyph>>> = LazyLock::new(|| {
    let mut tables = HashMap::new();
    let mut current = "";
    for line in include_str!("fonts.txt").lines() {
        match glyph_line(line) {
            Some((letter, glyph)) => {
                let table: &mut HashMap<char, Glyph> = tables.entry(current).or_default();
                table.insert(letter, glyph);
            }
            None => current = line,
        }
    }
    tables
});

fn glyph_line(line: &str) -> Option<(char, Glyph)> {
    let mut fields = line.split(' ');
    let letter = u32::from_str_radix(fields.next()?, 16).ok()?;
    let glyph = Glyph {
        code: fields.next()?.parse().ok()?,
        width: fields.next()?.parse().ok()?,
    };
    Some((char::from_u32(letter)?, glyph))
}
