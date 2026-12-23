//! Cursors of lists ordered by creation time and id, newest first.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE;
use chrono::{DateTime, Utc};
use cyberdyne_domain::text::iso_timestamp;
use uuid::Uuid;

const SEPARATOR: char = '\0';

pub fn encode(created_at: &DateTime<Utc>, id: Uuid) -> String {
    URL_SAFE.encode(format!("{}{SEPARATOR}{id}", iso_timestamp(created_at)))
}

/// An unreadable cursor is ignored, which restarts from the first page.
pub fn decode(cursor: &str) -> Option<(DateTime<Utc>, Uuid)> {
    let text = String::from_utf8(URL_SAFE.decode(cursor).ok()?).ok()?;
    let (created_at, id) = text.split_once(SEPARATOR)?;
    let created_at = DateTime::parse_from_rfc3339(created_at).ok()?;
    Some((created_at.to_utc(), id.parse().ok()?))
}

/// Drops the extra row fetched to learn whether another page follows, and points at that page.
pub fn next<T>(
    rows: &mut Vec<T>,
    limit: i64,
    key: impl Fn(&T) -> (DateTime<Utc>, Uuid),
) -> Option<String> {
    let has_more = rows.len() as i64 > limit;
    rows.truncate(limit as usize);
    let (created_at, id) = key(rows.last().filter(|_| has_more)?);
    Some(encode(&created_at, id))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failure should stop the test")]
mod tests {
    use super::*;

    #[test]
    fn cursors_are_the_ones_python_issued() {
        let id = Uuid::from_u128(1);
        for (moment, cursor) in [
            (
                "2026-01-02T03:04:05.12Z",
                "MjAyNi0wMS0wMlQwMzowNDowNS4xMjAwMDArMDA6MDAAMDAwMDAwMDAtMDAwMC0wMDAwLTAwMDAtMDAwMDAwMDAwMDAx",
            ),
            (
                "2026-01-02T03:04:05Z",
                "MjAyNi0wMS0wMlQwMzowNDowNSswMDowMAAwMDAwMDAwMC0wMDAwLTAwMDAtMDAwMC0wMDAwMDAwMDAwMDE=",
            ),
        ] {
            let moment: DateTime<Utc> = moment.parse().unwrap();
            assert_eq!(encode(&moment, id), cursor);
            assert_eq!(decode(cursor), Some((moment, id)));
        }
        for bad in ["", "@@@", "é", "bm90IGEgY3Vyc29y"] {
            assert_eq!(decode(bad), None, "{bad}");
        }
    }
}
