//! Text rules shared by several contexts.

use chrono::{DateTime, SecondsFormat, Timelike, Utc};
use uuid::Uuid;

/// Lowercase words of letters and digits joined by single hyphens.
pub fn is_kebab_case(text: &str) -> bool {
    text.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

/// Quotes a value the way existing error messages do (Python's `repr`), which clients may show.
pub fn quoted(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for letter in text.chars() {
        match letter {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\\' => out.push_str("\\\\"),
            letter if letter == quote => {
                out.push('\\');
                out.push(letter);
            }
            letter if letter.is_control() => out.push_str(&format!("\\x{:02x}", letter as u32)),
            letter => out.push(letter),
        }
    }
    out.push(quote);
    out
}

/// A moment as Python's `isoformat` writes it: no fraction, or exactly six digits.
pub fn iso_timestamp(moment: &DateTime<Utc>) -> String {
    let precision = if moment.nanosecond() / 1000 == 0 {
        SecondsFormat::Secs
    } else {
        SecondsFormat::Micros
    };
    moment.to_rfc3339_opts(precision, false)
}

/// Accepts what Python's `UUID()` does: braces, a `urn:uuid:` prefix, and hyphens anywhere.
pub fn lenient_uuid(text: &str) -> Option<Uuid> {
    let digits = text.replace("urn:", "").replace("uuid:", "");
    let digits = digits.trim_matches(['{', '}']).replace('-', "");
    (digits.len() == 32)
        .then(|| Uuid::try_parse(&digits).ok())
        .flatten()
}

/// White space to Python's `str.strip` and `str.split`: also the ASCII separators.
pub fn is_python_space(letter: char) -> bool {
    letter.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&letter)
}

/// The first `limit` characters.
pub fn head(text: &str, limit: usize) -> &str {
    match text.char_indices().nth(limit) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

/// The last `limit` characters.
pub fn tail(text: &str, limit: usize) -> &str {
    let skipped = text.chars().count().saturating_sub(limit);
    match text.char_indices().nth(skipped) {
        Some((start, _)) => &text[start..],
        None => "",
    }
}

/// Lowercase, with every run of other characters than letters and digits as one hyphen.
pub fn slugify(text: &str) -> String {
    text.to_lowercase()
        .split(|letter: char| !letter.is_ascii_lowercase() && !letter.is_ascii_digit())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Trimmed, or `None` when nothing is left.
pub fn non_blank(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

/// A name that is not one of an enum's.
#[derive(Debug, thiserror::Error)]
#[error("unexpected name: {0}")]
pub struct UnknownName(pub String);

/// An enum stored and sent as text, spelled exactly one way.
#[macro_export]
macro_rules! text_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }

            pub fn parse(text: &str) -> Option<Self> {
                match text { $($text => Some(Self::$variant),)+ _ => None }
            }
        }

        impl std::str::FromStr for $name {
            type Err = $crate::text::UnknownName;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Self::parse(text).ok_or_else(|| $crate::text::UnknownName(text.to_owned()))
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_match_isoformat() {
        for (input, expected) in [
            ("2026-01-02T03:04:05Z", "2026-01-02T03:04:05+00:00"),
            (
                "2026-01-02T03:04:05.12Z",
                "2026-01-02T03:04:05.120000+00:00",
            ),
        ] {
            assert_eq!(iso_timestamp(&input.parse().unwrap()), expected);
        }
    }

    #[test]
    fn uuids_are_read_as_python_does() {
        let id = Uuid::from_u128(0x550e8400_e29b_41d4_a716_446655440000);
        for good in [
            "550e8400-e29b-41d4-a716-446655440000",
            "550E8400E29B41D4A716446655440000",
            "{550e8400-e29b-41d4-a716-446655440000}",
            "urn:uuid:550e8400-e29b-41d4-a716-446655440000",
        ] {
            assert_eq!(lenient_uuid(good), Some(id), "{good}");
        }
        for bad in ["", "report.csv", "550e8400"] {
            assert_eq!(lenient_uuid(bad), None, "{bad}");
        }
    }

    #[test]
    fn head_and_tail_count_characters() {
        assert_eq!((head("aéb", 2), tail("aéb", 2)), ("aé", "éb"));
        assert_eq!(
            (head("ab", 5), tail("ab", 5), tail("", 5)),
            ("ab", "ab", "")
        );
    }

    #[test]
    fn kebab_case() {
        for good in ["a", "ohms-law", "3d-math-2"] {
            assert!(is_kebab_case(good), "{good}");
        }
        for bad in ["", "-a", "a-", "a--b", "Ohms Law", "a_b", "é"] {
            assert!(!is_kebab_case(bad), "{bad}");
        }
    }

    #[test]
    fn slugs() {
        for (text, expected) in [
            ("  Hello World!! ", "hello-world"),
            ("a/b/c", "a-b-c"),
            ("Ação_1", "a-o-1"),
            ("!!!", ""),
        ] {
            assert_eq!(slugify(text), expected);
        }
    }

    #[test]
    fn quoting_matches_python() {
        for (text, expected) in [
            ("Bad Slug", "'Bad Slug'"),
            ("it's", "\"it's\""),
            ("it's \"x\"", "'it\\'s \"x\"'"),
            ("a\n\u{1}é\\", "'a\\n\\x01é\\\\'"),
        ] {
            assert_eq!(quoted(text), expected);
        }
    }
}
