#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Mutex;

use async_trait::async_trait;
use cyberdyne_application::access::wallet_access;
use cyberdyne_domain::access::{AccessError, AccessReader, WalletAccess, normalize_wallet_address};

#[derive(Default)]
struct Spy(Mutex<Vec<String>>);

#[async_trait]
impl AccessReader for Spy {
    async fn read_access(&self, address: &str) -> Result<WalletAccess, AccessError> {
        self.0.lock().unwrap().push(address.to_owned());
        Ok(WalletAccess::none(address))
    }
}

#[tokio::test]
async fn the_reader_gets_the_normalized_address() {
    let spy = Spy::default();
    let sent = format!(" 0xABCDef{} ", "0".repeat(34));
    let access = wallet_access(&spy, &sent).await.unwrap();
    let normalized = format!("0xabcdef{}", "0".repeat(34));
    assert_eq!(*spy.0.lock().unwrap(), [normalized]);
    assert!(!access.has_access_nft);
}

#[tokio::test]
async fn a_malformed_address_is_rejected_before_reading() {
    let spy = Spy::default();
    let error = wallet_access(&spy, "not-an-address").await.unwrap_err();
    assert_eq!(
        error.to_string(),
        "not a valid EVM address: 'not-an-address'"
    );
    assert!(spy.0.lock().unwrap().is_empty());
}

#[test]
fn malformed_addresses() {
    for bad in [
        String::new(),
        "0x123".to_owned(),
        "1".repeat(40),
        format!("0x{}", "z".repeat(40)),
        format!("0x{}", "1".repeat(41)),
        format!("0X{}", "1".repeat(40)),
        format!("0x{}", "é".repeat(20)),
    ] {
        assert!(normalize_wallet_address(&bad).is_err(), "{bad:?}");
    }
}
