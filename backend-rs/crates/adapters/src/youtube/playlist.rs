//! Reads the pages of a playlist. Two layouts are in use: `playlistVideoRenderer` and the
//! newer `lockupViewModel`.

use std::collections::HashSet;
use std::sync::LazyLock;

use cyberdyne_domain::youtube::{PlaylistVideo, YouTubeError};
use regex::Regex;
use serde_json::Value;

use super::unavailable;
use crate::web::{items, optional_text};

/// Words telling a missing playlist from YouTube failing.
const MISSING: [&str; 5] = [
    "does not exist",
    "not exist",
    "private",
    "unavailable",
    "removed",
];

/// Text is either plain or split into runs.
fn label(value: &Value) -> Option<String> {
    let text = match value["simpleText"].as_str() {
        Some(text) => text.to_owned(),
        None => items(&value["runs"])
            .iter()
            .filter_map(|run| run["text"].as_str())
            .collect(),
    };
    (!text.is_empty()).then_some(text)
}

pub fn error_alert(page: &Value) -> Option<String> {
    items(&page["alerts"])
        .iter()
        .filter_map(Value::as_object)
        .flat_map(|alert| alert.values())
        .filter(|alert| alert["type"] == "ERROR")
        .find_map(|alert| label(&alert["text"]))
}

pub fn explain(playlist_id: &str, alert: &str) -> YouTubeError {
    let lowercase = alert.to_lowercase();
    if MISSING.iter().any(|word| lowercase.contains(word)) {
        return YouTubeError::PlaylistNotFound(format!(
            "playlist {playlist_id} does not exist or is private"
        ));
    }
    unavailable(alert)
}

pub fn title(page: &Value) -> Option<String> {
    optional_text(&page["metadata"]["playlistMetadataRenderer"], "title")
}

/// The owner; the first one of a shared playlist.
pub fn channel(page: &Value) -> Option<String> {
    #[allow(clippy::unwrap_used, reason = "the pattern is a constant")]
    static SHARED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^by (.+) and \d+ others?$").unwrap());
    let sidebar = &page["sidebar"]["playlistSidebarRenderer"]["items"];
    let owner = label(&page["header"]["playlistHeaderRenderer"]["ownerText"]).or_else(|| {
        items(sidebar).iter().find_map(|item| {
            let info = &item["playlistSidebarSecondaryInfoRenderer"];
            label(&info["videoOwner"]["videoOwnerRenderer"]["title"])
        })
    })?;
    let first = SHARED.captures(&owner).and_then(|found| found.get(1));
    Some(match first {
        Some(first) => first.as_str().to_owned(),
        None => owner,
    })
}

/// Seconds of `1:02:03`; `None` for badges such as `LIVE`.
fn seconds(clock: &str) -> Option<i64> {
    let parts: Option<Vec<i64>> = clock
        .trim()
        .split(':')
        .map(|part| part.parse().ok())
        .collect();
    let parts = parts.filter(|parts| (2..=4).contains(&parts.len()))?;
    let (days, clock) = parts.split_at(parts.len().saturating_sub(3));
    let clock = clock.iter().fold(0, |total, part| total * 60 + part);
    Some(days.iter().sum::<i64>() * 86_400 + clock)
}

fn filled(duration: Option<i64>) -> Option<i64> {
    duration.filter(|seconds| *seconds > 0)
}

fn video_from_renderer(video: &Value) -> Option<PlaylistVideo> {
    let length = video["lengthSeconds"]
        .as_i64()
        .or_else(|| video["lengthSeconds"].as_str()?.parse().ok());
    Some(PlaylistVideo {
        video_id: optional_text(video, "videoId")?,
        title: label(&video["title"]).unwrap_or_default(),
        duration_s: filled(length.or_else(|| seconds(&label(&video["lengthText"])?))),
    })
}

fn video_from_lockup(video: &Value) -> Option<PlaylistVideo> {
    if video["contentType"] != "LOCKUP_CONTENT_TYPE_VIDEO" {
        return None;
    }
    let overlays = items(&video["contentImage"]["thumbnailViewModel"]["overlays"]);
    let badge = overlays
        .iter()
        .flat_map(|overlay| {
            let bottom = &overlay["thumbnailBottomOverlayViewModel"]["badges"];
            let badges = &overlay["thumbnailOverlayBadgeViewModel"]["thumbnailBadges"];
            items(bottom).iter().chain(items(badges))
        })
        .find_map(|badge| badge["thumbnailBadgeViewModel"]["text"].as_str());
    let title = &video["metadata"]["lockupMetadataViewModel"]["title"];
    Some(PlaylistVideo {
        video_id: optional_text(video, "contentId")?,
        title: optional_text(title, "content").unwrap_or_default(),
        duration_s: filled(badge.and_then(seconds)),
    })
}

/// The token of the next page, wherever this layout keeps it.
fn continuation_token(item: &Value) -> Option<String> {
    let renderer = &item["continuationItemRenderer"];
    let model = &item["continuationItemViewModel"]["continuationCommand"];
    [
        &renderer["continuationEndpoint"],
        &renderer["button"]["buttonRenderer"]["command"],
        &model["innertubeCommand"],
    ]
    .into_iter()
    .flat_map(|command| {
        items(&command["commandExecutorCommand"]["commands"])
            .iter()
            .chain([command])
    })
    .find_map(|command| optional_text(&command["continuationCommand"], "token"))
}

/// The videos read so far, and where the next ones are.
#[derive(Default)]
pub struct Listing {
    pub videos: Vec<PlaylistVideo>,
    next: Option<String>,
    seen: HashSet<String>,
}

impl Listing {
    /// `None` at the end, or when YouTube starts to repeat itself.
    pub fn next_page(&mut self) -> Option<String> {
        let token = self.next.take()?;
        self.seen.insert(token.clone()).then_some(token)
    }

    pub fn read_first(&mut self, page: &Value) {
        let tabs = &page["contents"]["twoColumnBrowseResultsRenderer"]["tabs"];
        for tab in items(tabs) {
            let tab = &tab["tabRenderer"];
            if tab["selected"] == true {
                self.read(&tab["content"]["sectionListRenderer"]["contents"]);
            }
        }
    }

    pub fn read_continuation(&mut self, page: &Value) {
        for list in ["onResponseReceivedActions", "onResponseReceivedEndpoints"] {
            for action in items(&page[list]) {
                self.read(&action["appendContinuationItemsAction"]["continuationItems"]);
            }
        }
    }

    /// Lists are nested; the innermost one holding a token says where to continue, since the
    /// outer ones continue with recommendations.
    fn read(&mut self, list: &Value) {
        let mut token = None;
        for item in items(list) {
            self.read(&item["itemSectionRenderer"]["contents"]);
            self.read(&item["playlistVideoListRenderer"]["contents"]);
            self.videos
                .extend(video_from_renderer(&item["playlistVideoRenderer"]));
            self.videos
                .extend(video_from_lockup(&item["lockupViewModel"]));
            token = token.or_else(|| continuation_token(item));
        }
        if self.next.is_none() {
            self.next = token;
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn lockup(id: &str, title: &str, badge: &str) -> Value {
        json!({"lockupViewModel": {
            "contentId": id,
            "contentType": "LOCKUP_CONTENT_TYPE_VIDEO",
            "contentImage": {"thumbnailViewModel": {"overlays": [
                {"thumbnailBottomOverlayViewModel": {"badges": [
                    {"thumbnailBadgeViewModel": {"text": badge}},
                ]}},
            ]}},
            "metadata": {"lockupMetadataViewModel": {"title": {"content": title}}},
        }})
    }

    fn renderer(id: &str, title: &str, seconds: Option<&str>) -> Value {
        json!({"playlistVideoRenderer": {
            "videoId": id,
            "title": {"runs": [{"text": title}]},
            "lengthSeconds": seconds,
        }})
    }

    fn more(token: &str) -> Value {
        json!({"continuationItemRenderer": {"continuationEndpoint": {
            "commandExecutorCommand": {"commands": [
                {"playlistVotingRefreshPopupCommand": {}},
                {"continuationCommand": {"token": token}},
            ]},
        }}})
    }

    fn first_page(sections: Value) -> Value {
        json!({"contents": {"twoColumnBrowseResultsRenderer": {"tabs": [
            {"tabRenderer": {"selected": true, "content": {
                "sectionListRenderer": {"contents": sections},
            }}},
        ]}}})
    }

    fn next_page(items: Value) -> Value {
        json!({"onResponseReceivedActions": [
            {"appendContinuationItemsAction": {"continuationItems": items}},
        ]})
    }

    fn video(id: &str, title: &str, duration_s: Option<i64>) -> PlaylistVideo {
        PlaylistVideo {
            video_id: id.to_owned(),
            title: title.to_owned(),
            duration_s,
        }
    }

    #[test]
    fn both_layouts_are_read_across_pages() {
        let mut listing = Listing::default();
        listing.read_first(&first_page(json!([
            {"itemSectionRenderer": {"contents": [
                {"playlistVideoListRenderer": {"contents": [
                    renderer("a", "First", Some("75")),
                    renderer("b", "[Private video]", None),
                    more("page-2"),
                ]}},
            ]}},
            more("recommendations"),
        ])));
        assert_eq!(listing.next_page().as_deref(), Some("page-2"));
        listing.read_continuation(&next_page(json!([
            lockup("c", "Third", "1:02:03"),
            lockup("d", "Now", "LIVE"),
            more("page-2"),
        ])));
        assert_eq!(listing.next_page(), None);
        assert_eq!(
            listing.videos,
            [
                video("a", "First", Some(75)),
                video("b", "[Private video]", None),
                video("c", "Third", Some(3723)),
                video("d", "Now", None),
            ]
        );
    }

    #[test]
    fn a_recommended_playlist_is_not_a_video() {
        let mut other = lockup("PL1", "Mix", "12 videos");
        other["lockupViewModel"]["contentType"] = json!("LOCKUP_CONTENT_TYPE_PLAYLIST");
        let mut listing = Listing::default();
        listing.read_first(&first_page(json!([other])));
        assert!(listing.videos.is_empty());
    }

    #[test]
    fn names_come_from_the_header() {
        let mut page = json!({
            "metadata": {"playlistMetadataRenderer": {"title": "Networks"}},
            "header": {"playlistHeaderRenderer": {
                "ownerText": {"runs": [{"text": "by Ada and 2 others"}]},
            }},
        });
        assert_eq!(title(&page).as_deref(), Some("Networks"));
        assert_eq!(channel(&page).as_deref(), Some("Ada"));
        page["header"] = json!({});
        assert_eq!(channel(&page), None);
        page["sidebar"] = json!({"playlistSidebarRenderer": {"items": [
            {"playlistSidebarPrimaryInfoRenderer": {}},
            {"playlistSidebarSecondaryInfoRenderer": {"videoOwner": {"videoOwnerRenderer": {
                "title": {"runs": [{"text": "Ada"}]},
            }}}},
        ]}});
        assert_eq!(channel(&page).as_deref(), Some("Ada"));
    }

    #[test]
    fn alerts_tell_missing_from_failing() {
        let page = json!({"alerts": [{"alertRenderer": {
            "type": "ERROR",
            "text": {"runs": [{"text": "The playlist does not exist."}]},
        }}]});
        let alert = error_alert(&page).unwrap();
        assert!(matches!(
            explain("PL1", &alert),
            YouTubeError::PlaylistNotFound(_)
        ));
        assert!(matches!(
            explain("PL1", "Unknown error."),
            YouTubeError::Unavailable(_)
        ));
        let notice = json!({"alerts": [{"alertWithButtonRenderer": {
            "type": "INFO", "text": {"simpleText": "Unavailable videos are hidden"},
        }}]});
        assert_eq!(error_alert(&notice), None);
    }
}
