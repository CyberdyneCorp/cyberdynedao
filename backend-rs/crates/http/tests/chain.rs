//! What is read from the chain: the DAO treasury and wallets' access tokens.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;

use async_trait::async_trait;
use axum::http::StatusCode;
use cyberdyne_adapters::access::StaticAccessReader;
use cyberdyne_adapters::chain::UnimplementedChainReader;
use cyberdyne_domain::access::{AccessError, AccessReader, AccessTraits, WalletAccess};
use cyberdyne_http::AppState;
use cyberdyne_testkit::{with_service, with_state};
use serde_json::json;

const WALLET: &str = "0x1111111111111111111111111111111111111111";
const OVERVIEW: &str = "/api/v1/dao/overview";

fn configured(state: &mut AppState) {
    let settings = Arc::make_mut(&mut state.settings);
    settings.dao_treasury_address = Some("0xTreasury".to_owned());
    settings.dao_holders_count = 42;
}

fn access_tier(address: &str) -> String {
    format!("/api/v1/wallet/{address}/access-tier")
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn the_treasury_overview_sends_money_as_floats() {
    with_state(configured, |client, _| async move {
        let reply = client.get(OVERVIEW).await;
        assert_eq!(reply.status, StatusCode::OK);
        let body = reply.json();
        assert_eq!(body["holders"], 42);
        let snapshot = &body["snapshot"];
        assert_eq!(snapshot["treasuryAddress"], "0xTreasury");
        assert_eq!(snapshot["totalUsdValue"], 4_405_015.59);
        assert_eq!(snapshot["tokenBalances"][0]["change24hPct"], 2.34);
        let text = String::from_utf8(reply.bytes).unwrap();
        assert!(text.contains(r#""variableDebt":0.0,"supplyApy":0.0423"#));
        // Served from the cache: the very same snapshot.
        assert_eq!(client.get(OVERVIEW).await.json(), body);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_unconfigured_or_unreadable_treasury_is_reported() {
    with_service(|client, _| async move {
        let reply = client.get(OVERVIEW).await;
        assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
        let detail = "DAO_TREASURY_ADDRESS is not configured — cannot read snapshot";
        assert_eq!(reply.json(), json!({ "detail": detail }));
    })
    .await;
    let unreadable = |state: &mut AppState| {
        configured(state);
        state.chain = Arc::new(UnimplementedChainReader);
    };
    with_state(unreadable, |client, _| async move {
        assert_eq!(client.get(OVERVIEW).await.status, StatusCode::BAD_GATEWAY);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn wallets_have_no_access_by_default() {
    with_service(|client, _| async move {
        let reply = client.get(&access_tier(WALLET)).await;
        assert_eq!(reply.status, StatusCode::OK);
        let expected = json!({
            "address": WALLET, "hasAccessNft": false, "tokenCount": 0,
            "traits": {
                "learning": false, "frontend": false, "backend": false,
                "blogCreator": false, "admin": false, "marketplace": false,
            },
        });
        assert_eq!(reply.json(), expected);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn a_malformed_wallet_address_is_a_bad_request() {
    with_service(|client, _| async move {
        let reply = client.get(&access_tier("not-an-address")).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
        let detail = "not a valid EVM address: 'not-an-address'";
        assert_eq!(reply.json(), json!({ "detail": detail }));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn granted_traits_are_shown() {
    let grant = WalletAccess {
        address: WALLET.to_owned(),
        has_access_nft: true,
        token_count: 2,
        traits: AccessTraits {
            learning: true,
            blog_creator: true,
            ..AccessTraits::default()
        },
    };
    let granted =
        |state: &mut AppState| state.access = Arc::new(StaticAccessReader::with_grants([grant]));
    with_state(granted, |client, _| async move {
        let body = client.get(&access_tier(WALLET)).await.json();
        assert_eq!(
            (&body["hasAccessNft"], &body["tokenCount"]),
            (&json!(true), &json!(2))
        );
        let traits = &body["traits"];
        assert_eq!(traits["learning"], true);
        assert_eq!(traits["blogCreator"], true);
        assert_eq!(traits["admin"], false);
    })
    .await;
}

struct Unreadable;

#[async_trait]
impl AccessReader for Unreadable {
    async fn read_access(&self, _: &str) -> Result<WalletAccess, AccessError> {
        Err(AccessError::Unreadable("rpc down".to_owned()))
    }
}

#[tokio::test]
#[ignore = "needs TEST_DATABASE_URL"]
async fn an_unreadable_chain_is_a_bad_gateway() {
    let unreadable = |state: &mut AppState| state.access = Arc::new(Unreadable);
    with_state(unreadable, |client, _| async move {
        let reply = client.get(&access_tier(WALLET)).await;
        assert_eq!(reply.status, StatusCode::BAD_GATEWAY);
        assert_eq!(reply.json(), json!({ "detail": "rpc down" }));
    })
    .await;
}
