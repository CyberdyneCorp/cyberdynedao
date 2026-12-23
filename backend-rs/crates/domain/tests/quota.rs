#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use chrono::{DateTime, Utc};
use cyberdyne_domain::quota::{FreeLimits, QuotaMeter, QuotaPeriod};

fn at(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

#[test]
fn period_key_and_reset() {
    let noon = at("2026-06-15T12:00:00Z");
    for (period, now, key, reset) in [
        (
            QuotaPeriod::Monthly,
            noon,
            "2026-06",
            "2026-07-01T00:00:00Z",
        ),
        (
            QuotaPeriod::Daily,
            noon,
            "2026-06-15",
            "2026-06-16T00:00:00Z",
        ),
        (
            QuotaPeriod::Monthly,
            at("2026-12-20T09:00:00Z"),
            "2026-12",
            "2027-01-01T00:00:00Z",
        ),
        (
            QuotaPeriod::Daily,
            at("2028-02-28T23:59:59Z"),
            "2028-02-28",
            "2028-02-29T00:00:00Z",
        ),
        (
            QuotaPeriod::Monthly,
            at("2026-01-31T00:00:00Z"),
            "2026-01",
            "2026-02-01T00:00:00Z",
        ),
    ] {
        assert_eq!(period.key(now), key);
        assert_eq!(period.reset_at(now), at(reset));
    }
}

#[test]
fn meters_are_named_as_stored() {
    for meter in QuotaMeter::ALL {
        assert_eq!(QuotaMeter::parse(meter.as_str()), Some(meter));
    }
    assert_eq!(QuotaMeter::parse("bogus"), None);
}

#[test]
fn an_override_affects_only_its_meter() {
    let limits = FreeLimits {
        tutor_messages: Some(1),
        ..FreeLimits::default()
    };
    assert_eq!(limits.of(QuotaMeter::TutorMessages), 1);
    assert_eq!(limits.of(QuotaMeter::Scans), 5);
    assert_eq!(limits.of(QuotaMeter::CodeRuns), 20);
}
