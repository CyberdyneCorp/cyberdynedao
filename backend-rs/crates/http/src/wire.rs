//! JSON details that must match what clients already receive.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// UTC timestamps as pydantic writes them: no fraction, or exactly six digits, then `Z`.
/// Use as `#[serde(with = "wire::timestamp")]`, or `wire::optional_timestamp` for options.
pub mod timestamp {
    use chrono::{DateTime, SecondsFormat, Timelike, Utc};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn format(value: &DateTime<Utc>) -> String {
        let precision = if value.nanosecond() / 1000 == 0 {
            SecondsFormat::Secs
        } else {
            SecondsFormat::Micros
        };
        value.to_rfc3339_opts(precision, true)
    }

    pub fn serialize<S: Serializer>(value: &DateTime<Utc>, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(&format(value))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<DateTime<Utc>, D::Error> {
        DateTime::deserialize(input)
    }
}

pub mod optional_timestamp {
    use chrono::{DateTime, Utc};
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        value: &Option<DateTime<Utc>>,
        out: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(value) => super::timestamp::serialize(value, out),
            None => out.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        input: D,
    ) -> Result<Option<DateTime<Utc>>, D::Error> {
        Option::deserialize(input)
    }
}

/// Tells a field sent as null, `Some(None)`, from an absent one. Needs `#[serde(default)]` too.
pub fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    input: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::deserialize(input).map(Some)
}

/// An object as pairs, in the order sent.
pub fn pairs<'de, K, V, D>(input: D) -> Result<Vec<(K, V)>, D::Error>
where
    K: Deserialize<'de>,
    V: Deserialize<'de>,
    D: Deserializer<'de>,
{
    struct Pairs<K, V>(PhantomData<(K, V)>);

    impl<'de, K: Deserialize<'de>, V: Deserialize<'de>> Visitor<'de> for Pairs<K, V> {
        type Value = Vec<(K, V)>;

        fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("an object")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut pairs = Vec::new();
            while let Some(pair) = map.next_entry()? {
                pairs.push(pair);
            }
            Ok(pairs)
        }
    }

    input.deserialize_map(Pairs(PhantomData))
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use serde::Deserialize;

    #[test]
    fn null_differs_from_absent_and_objects_keep_their_order() {
        #[derive(Deserialize)]
        struct Body {
            #[serde(default, deserialize_with = "super::present")]
            parent: Option<Option<u8>>,
            #[serde(deserialize_with = "super::pairs")]
            order: Vec<(String, i32)>,
        }
        let read = |text| serde_json::from_str::<Body>(text).unwrap();
        assert_eq!(read(r#"{"order": {}}"#).parent, None);
        assert_eq!(read(r#"{"order": {}, "parent": null}"#).parent, Some(None));
        let order = read(r#"{"order": {"b": 1, "a": 2}, "parent": 1}"#).order;
        assert_eq!(order, [("b".to_owned(), 1), ("a".to_owned(), 2)]);
    }

    #[test]
    fn timestamps_match_pydantic() {
        for (input, expected) in [
            ("2026-01-02T03:04:05Z", "2026-01-02T03:04:05Z"),
            ("2026-01-02T03:04:05.001Z", "2026-01-02T03:04:05.001000Z"),
            ("2026-01-02T03:04:05.12Z", "2026-01-02T03:04:05.120000Z"),
            ("2026-01-02T03:04:05.123456Z", "2026-01-02T03:04:05.123456Z"),
        ] {
            let value: DateTime<Utc> = input.parse().unwrap();
            assert_eq!(super::timestamp::format(&value), expected);
        }
    }
}
