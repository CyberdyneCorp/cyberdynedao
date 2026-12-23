#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use cyberdyne_domain::auth_identity::{
    Principal, ServicePrincipal, UserPrincipal, UserProfile, principal_from_access_token,
    profile_from_users_me,
};
use serde_json::{Value, json};
use uuid::Uuid;

const USER_ID: &str = "550e8400-e29b-41d4-a716-446655440000";

/// Claims shaped like a live CyberdyneAuth access token. A null override removes the claim.
fn map(overrides: Value) -> Option<Principal> {
    let mut claims = json!({
        "iss": "cyberdyne-auth", "type": "access", "sub": USER_ID,
        "scope": "content:read", "exp": 4_102_444_800_i64, "iat": 4_102_441_200_i64,
    });
    let claims = claims.as_object_mut().unwrap();
    for (key, value) in overrides.as_object().unwrap() {
        if value.is_null() {
            claims.remove(key);
        } else {
            claims.insert(key.clone(), value.clone());
        }
    }
    principal_from_access_token(claims)
}

fn user(overrides: Value) -> UserPrincipal {
    match map(overrides) {
        Some(Principal::User(user)) => user,
        other => panic!("expected a user, got {other:?}"),
    }
}

fn service(overrides: Value) -> ServicePrincipal {
    match map(overrides) {
        Some(Principal::Service(service)) => service,
        other => panic!("expected a service, got {other:?}"),
    }
}

fn scopes(user: &UserPrincipal) -> Vec<&str> {
    user.scopes.iter().map(String::as_str).collect()
}

#[test]
fn user_token_maps_to_user() {
    let user = user(json!({}));
    assert_eq!(user.user_id, Uuid::parse_str(USER_ID).unwrap());
    assert_eq!(scopes(&user), ["content:read"]);
    assert_eq!(user.audience, None);
    assert_eq!(user.expires_at.timestamp(), 4_102_444_800);
    assert!(!user.is_admin);
}

#[test]
fn scopes_are_a_string_or_a_list_without_duplicates() {
    assert_eq!(
        scopes(&user(json!({ "scope": "a:b c:d a:b" }))),
        ["a:b", "c:d"]
    );
    assert_eq!(
        scopes(&user(json!({ "scope": ["a", "b", ""] }))),
        ["a", "b"]
    );
    for empty in [json!(null), json!(""), json!("   ")] {
        assert!(user(json!({ "scope": empty })).scopes.is_empty());
    }
}

#[test]
fn a_list_audience_is_ignored() {
    assert_eq!(user(json!({ "aud": ["a", "b"] })).audience, None);
    assert_eq!(
        user(json!({ "aud": "api" })).audience.as_deref(),
        Some("api")
    );
}

#[test]
fn username_falls_back_to_email() {
    assert_eq!(
        user(json!({ "email": "alice@x.io" })).username.as_deref(),
        Some("alice@x.io")
    );
    assert_eq!(user(json!({})).username, None);
}

#[test]
fn any_admin_flag_makes_an_admin() {
    for flag in ["is_superuser", "is_admin", "is_staff"] {
        assert!(user(json!({ flag: true })).is_admin, "{flag}");
        assert!(!user(json!({ flag: false })).is_admin, "{flag}");
    }
}

#[test]
fn pro_is_the_bare_entitlement_or_any_plan() {
    assert!(user(json!({ "entitlements": ["pro"] })).is_pro());
    assert!(user(json!({ "entitlements": ["pro:annual"] })).is_pro());
    assert!(user(json!({ "entitlements": "x pro:monthly" })).is_pro());
    assert!(!user(json!({ "entitlements": ["professional"] })).is_pro());
    assert!(!user(json!({})).is_pro());
}

#[test]
fn unusable_claims_identify_nobody() {
    for overrides in [
        json!({ "exp": null }),
        json!({ "exp": "never" }),
        json!({ "sub": null }),
        json!({ "sub": 12345 }),
        json!({ "sub": "alice" }),
    ] {
        assert_eq!(map(overrides.clone()), None, "{overrides}");
    }
}

#[test]
fn client_credentials_token_maps_to_service() {
    let service = service(json!({
        "type": "service", "sub": "cyb_chat", "client_id": "cyb_chat", "scope": "cyberrag:query",
    }));
    assert_eq!(service.client_id, "cyb_chat");
    assert!(service.scopes.contains("cyberrag:query"));
}

#[test]
fn client_without_a_human_handle_is_a_service() {
    service(json!({ "type": null, "sub": "cyb_chat", "client_id": "cyb_chat" }));
    // A user token issued through a client keeps its user.
    user(json!({ "client_id": "some_client", "username": "alice" }));
    user(json!({ "client_id": "some_client" }));
}

fn profile(email: Option<&str>, wallet: Option<&str>) -> UserProfile {
    let payload = json!({ "id": USER_ID, "email": email, "wallet_address": wallet });
    profile_from_users_me(&payload).unwrap()
}

#[test]
fn profile_maps_the_upstream_body() {
    let payload = json!({
        "id": USER_ID, "email": "leo@example.com", "wallet_address": "0xABC",
        "organization_id": null, "is_email_verified": true, "is_staff": 1,
    });
    let profile = profile_from_users_me(&payload).unwrap();
    assert_eq!(profile.email.as_deref(), Some("leo@example.com"));
    assert_eq!(profile.wallet_address.as_deref(), Some("0xABC"));
    assert_eq!(profile.organization_id, None);
    assert!(profile.is_email_verified && profile.is_admin);
}

#[test]
fn profile_needs_a_valid_id() {
    assert_eq!(profile_from_users_me(&json!({ "email": "x@y.z" })), None);
    assert_eq!(profile_from_users_me(&json!({ "id": "not-a-uuid" })), None);
}

#[test]
fn display_name_prefers_email_then_wallet() {
    let wallet = Some("0x1234567890abcdef1234");
    assert_eq!(
        profile(Some("leo@example.com"), wallet)
            .display_name()
            .as_deref(),
        Some("leo")
    );
    assert_eq!(
        profile(None, wallet).display_name().as_deref(),
        Some("0x1234…1234")
    );
    assert_eq!(profile(None, None).display_name(), None);
}
