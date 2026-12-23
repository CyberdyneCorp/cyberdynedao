//! Removes personal and card data from the stored copy of a payment event.
//!
//! The copy serves only to recognise repeated events and to investigate problems, so ids, types
//! and amounts stay, and values under any of these names go.

use serde_json::Value;

const SENSITIVE: [&str; 16] = [
    "email",
    "customer_email",
    "receipt_email",
    "name",
    "phone",
    "address",
    "line1",
    "line2",
    "city",
    "state",
    "postal_code",
    "last4",
    "dynamic_last4",
    "iin",
    "bin",
    "fingerprint",
];

pub fn redacted(payload: &Value) -> Value {
    match payload {
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| {
                let kept = if SENSITIVE.contains(&name.to_lowercase().as_str()) {
                    "[redacted]".into()
                } else {
                    redacted(value)
                };
                (name.clone(), kept)
            })
            .collect(),
        Value::Array(items) => items.iter().map(redacted).collect(),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn masks_sensitive_names_at_any_depth() {
        let payload = json!({
            "id": "evt_1", "type": "checkout.session.completed",
            "data": { "object": {
                "id": "cs_123", "amount_total": 4900, "customer_email": "buyer@example.com",
                "customer_details": {
                    "Email": "buyer@example.com", "name": "Ada Lovelace", "phone": "+15551234567",
                    "address": { "line1": "1 Infinite Loop", "postal_code": "95014" },
                    "tax_ids": [{ "type": "eu_vat", "value": "DE123" }],
                },
            }},
        });
        let expected = json!({
            "id": "evt_1", "type": "checkout.session.completed",
            "data": { "object": {
                "id": "cs_123", "amount_total": 4900, "customer_email": "[redacted]",
                "customer_details": {
                    "Email": "[redacted]", "name": "[redacted]", "phone": "[redacted]",
                    "address": "[redacted]",
                    "tax_ids": [{ "type": "eu_vat", "value": "DE123" }],
                },
            }},
        });
        assert_eq!(redacted(&payload), expected);
    }

    #[test]
    fn masks_card_identifiers_inside_lists() {
        let card = json!({ "brand": "visa", "last4": "4242", "fingerprint": "abc" });
        let payload = json!({ "charges": [{ "id": "ch_1", "card": card }] });
        let masked = json!({ "brand": "visa", "last4": "[redacted]", "fingerprint": "[redacted]" });
        let expected = json!({ "charges": [{ "id": "ch_1", "card": masked }] });
        assert_eq!(redacted(&payload), expected);
    }

    #[test]
    fn keeps_scalars_and_the_original() {
        let payload = json!({ "id": "evt_1", "email": "x@y.com", "live": true, "n": 3 });
        let expected = json!({ "id": "evt_1", "email": "[redacted]", "live": true, "n": 3 });
        assert_eq!(redacted(&payload), expected);
        assert_eq!(payload["email"], "x@y.com");
    }
}
