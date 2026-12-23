//! Reads the video page, the player data and the captions file.

use std::sync::LazyLock;

use quick_xml::Reader;
use quick_xml::escape::resolve_html5_entity;
use quick_xml::events::Event;
use regex::{Captures, Regex};
use serde_json::Value;

use crate::web::{items, text};

#[allow(clippy::unwrap_used, reason = "the patterns are constants")]
fn pattern(text: &str) -> Regex {
    Regex::new(text).unwrap()
}

static API_KEY: LazyLock<Regex> =
    LazyLock::new(|| pattern(r#""INNERTUBE_API_KEY":\s*"([a-zA-Z0-9_-]+)""#));
static CONSENT: LazyLock<Regex> = LazyLock::new(|| pattern(r#"name="v" value="(.*?)""#));
static TAG: LazyLock<Regex> = LazyLock::new(|| pattern(r"<[^>]*>"));
static ENTITY: LazyLock<Regex> = LazyLock::new(|| pattern(r"&(#?)([0-9A-Za-z]+);"));

fn first_group(pattern: &Regex, text: &str) -> Option<String> {
    Some(pattern.captures(text)?.get(1)?.as_str().to_owned())
}

pub fn api_key(page: &str) -> Option<String> {
    first_group(&API_KEY, page)
}

pub fn asks_consent(page: &str) -> bool {
    page.contains(r#"action="https://consent.youtube.com/s""#)
}

pub fn consent_token(page: &str) -> Option<String> {
    first_group(&CONSENT, page)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Problem {
    NoCaptions,
    NoVideo,
    Refused(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Track {
    pub language: String,
    pub url: String,
}

fn check_playable(status: &Value) -> Result<(), Problem> {
    let reason = text(status, "reason");
    match (text(status, "status").as_str(), reason.as_str()) {
        ("" | "OK", _) => Ok(()),
        ("ERROR", "This video is unavailable") => Err(Problem::NoVideo),
        (_, "") => Err(Problem::Refused("the video is unplayable".to_owned())),
        _ => Err(Problem::Refused(format!(
            "the video is unplayable: {reason}"
        ))),
    }
}

/// The track of the first language that has one. Written captions win over generated ones.
pub fn choose_track(player: &Value, languages: &[&str]) -> Result<Track, Problem> {
    check_playable(&player["playabilityStatus"])?;
    let tracks = items(&player["captions"]["playerCaptionsTracklistRenderer"]["captionTracks"]);
    let find = |language: &str, generated: bool| {
        tracks.iter().rfind(|track| {
            track["languageCode"] == language && (track["kind"] == "asr") == generated
        })
    };
    let (language, track) = languages
        .iter()
        .find_map(|language| {
            let track = find(language, false).or_else(|| find(language, true))?;
            Some((*language, track))
        })
        .ok_or(Problem::NoCaptions)?;
    let url = text(track, "baseUrl").replace("&fmt=srv3", "");
    if url.contains("&exp=xpe") {
        let reason = "the captions need a proof of origin token";
        return Err(Problem::Refused(reason.to_owned()));
    }
    Ok(Track {
        language: language.to_owned(),
        url,
    })
}

/// Leaves what is not an entity as it is.
fn unescape(text: &str) -> String {
    let decode = |entity: &Captures<'_>| {
        let name = &entity[2];
        let decoded = if &entity[1] == "#" {
            let code = match name.strip_prefix(['x', 'X']) {
                Some(digits) => u32::from_str_radix(digits, 16).ok(),
                None => name.parse().ok(),
            };
            code.and_then(char::from_u32).map(String::from)
        } else {
            resolve_html5_entity(name).map(str::to_owned)
        };
        decoded.unwrap_or_else(|| entity[0].to_owned())
    };
    ENTITY.replace_all(text, decode).into_owned()
}

/// Joins the captions of a `<transcript><text>…</text>…</transcript>` file. Their text is
/// HTML, escaped once more to be XML. `None` when the file is something else.
pub fn captions_text(file: &str) -> Option<String> {
    let mut reader = Reader::from_str(file);
    let mut depth = 0;
    let mut current = String::new();
    let mut captions = Vec::new();
    let mut finished = false;
    loop {
        match reader.read_event().ok()? {
            Event::Start(_) => depth += 1,
            Event::Text(part) if depth == 2 => current.push_str(&part.decode().ok()?),
            Event::GeneralRef(entity) if depth == 2 => {
                current.push_str(&unescape(&format!("&{};", entity.decode().ok()?)));
            }
            Event::End(_) => {
                depth -= 1;
                finished = depth == 0;
                if depth == 1 {
                    captions.push(std::mem::take(&mut current));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let captions: Vec<String> = captions
        .iter()
        .map(|caption| TAG.replace_all(&unescape(caption), "").trim().to_owned())
        .filter(|caption| !caption.is_empty())
        .collect();
    finished.then(|| captions.join(" "))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn player(tracks: Value) -> Value {
        json!({
            "playabilityStatus": {"status": "OK"},
            "captions": {"playerCaptionsTracklistRenderer": {"captionTracks": tracks}},
        })
    }

    fn track(language: &str, kind: Option<&str>) -> Value {
        let name = kind.unwrap_or("written");
        json!({
            "baseUrl": format!("https://y/api/timedtext?lang={language}&name={name}&fmt=srv3"),
            "languageCode": language,
            "kind": kind,
        })
    }

    #[test]
    fn page_parts_are_found() {
        let page = r#"x"INNERTUBE_API_KEY": "AIza_-9","b""#;
        assert_eq!(api_key(page).as_deref(), Some("AIza_-9"));
        assert_eq!(api_key("<html>"), None);
        let form = r#"<form action="https://consent.youtube.com/s"><input name="v" value="cb.1">"#;
        assert!(asks_consent(form) && !asks_consent(page));
        assert_eq!(consent_token(form).as_deref(), Some("cb.1"));
    }

    #[test]
    fn written_captions_win_then_english_is_the_fallback() {
        let player = player(json!([
            track("en", None),
            track("pt", Some("asr")),
            track("pt", None)
        ]));
        let chosen = |languages: &[&str]| choose_track(&player, languages).unwrap();
        assert_eq!(
            chosen(&["pt", "en"]).url,
            "https://y/api/timedtext?lang=pt&name=written"
        );
        assert_eq!(chosen(&["fr", "en"]).language, "en");
        assert_eq!(choose_track(&player, &["fr"]), Err(Problem::NoCaptions));
    }

    #[test]
    fn refusals_are_told_apart() {
        let unplayable = |status: &str, reason: &str| {
            let player = json!({"playabilityStatus": {"status": status, "reason": reason}});
            choose_track(&player, &["en"])
        };
        assert_eq!(
            unplayable("ERROR", "This video is unavailable"),
            Err(Problem::NoVideo)
        );
        assert!(matches!(
            unplayable("LOGIN_REQUIRED", "Sign in to confirm you’re not a bot"),
            Err(Problem::Refused(_))
        ));
        assert_eq!(unplayable("OK", ""), Err(Problem::NoCaptions));
    }

    #[test]
    fn captions_become_one_text() {
        let file = r#"<?xml version="1.0" encoding="utf-8" ?><transcript>
            <text start="0" dur="1.5">it&amp;#39;s &lt;b&gt;bold&lt;/b&gt;</text>
            <text start="1.5" dur="1"> </text><text start="2"/>
            <text start="3">two
lines &amp;amp; a &quot;quote&quot; </text></transcript>"#;
        assert_eq!(
            captions_text(file).unwrap(),
            "it's bold two\nlines & a \"quote\""
        );
        assert_eq!(captions_text(""), None);
        assert_eq!(captions_text("<transcript><text>cut"), None);
    }
}
