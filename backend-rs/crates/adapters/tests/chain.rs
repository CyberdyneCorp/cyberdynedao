#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use cyberdyne_adapters::chain::{self, CachingChainReader, SampleChainReader, keep_warm};
use cyberdyne_adapters::settings::Settings;
use cyberdyne_domain::dao_treasury::{ChainReader, TreasuryError, TreasurySnapshot};

const TTL: Duration = Duration::from_secs(60);

/// Takes a second per read, counts reads, and fails the first `failures` of them.
#[derive(Default)]
struct Slow {
    reads: AtomicUsize,
    failures: usize,
}

#[async_trait]
impl ChainReader for Slow {
    async fn read_snapshot(&self, address: &str) -> Result<TreasurySnapshot, TreasuryError> {
        let earlier = self.reads.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_secs(1)).await;
        if earlier < self.failures {
            return Err(TreasuryError::ChainRead("rpc down".to_owned()));
        }
        SampleChainReader.read_snapshot(address).await
    }
}

fn cached(failures: usize) -> (Arc<Slow>, CachingChainReader) {
    let slow = Arc::new(Slow {
        failures,
        ..Slow::default()
    });
    (slow.clone(), CachingChainReader::new(slow, TTL))
}

impl Slow {
    fn count(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

fn settings(vars: &[(&str, &str)]) -> Settings {
    let vars = vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned()));
    Settings::from_vars(vars).unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_snapshot_is_kept_until_it_expires() {
    let (slow, reader) = cached(0);
    let first = reader.read_snapshot("0xABC").await;
    assert_eq!(reader.read_snapshot("0xabc").await, first);
    assert_eq!(slow.count(), 1);
    reader.read_snapshot("0xdef").await.unwrap();
    assert_eq!(slow.count(), 2);
    tokio::time::sleep(TTL).await;
    reader.read_snapshot("0xabc").await.unwrap();
    assert_eq!(slow.count(), 3);
}

#[tokio::test(start_paused = true)]
async fn concurrent_callers_share_one_read() {
    let (slow, reader) = cached(0);
    let (a, b, c) = tokio::join!(
        reader.read_snapshot("0xabc"),
        reader.read_snapshot("0xabc"),
        reader.read_snapshot("0xabc"),
    );
    assert_eq!(slow.count(), 1);
    assert!(a.is_ok() && a == b && b == c);
}

#[tokio::test(start_paused = true)]
async fn a_failure_is_shared_but_not_kept() {
    let (slow, reader) = cached(1);
    let (a, b) = tokio::join!(reader.read_snapshot("0xabc"), reader.read_snapshot("0xabc"));
    assert!(a.is_err() && a == b);
    assert_eq!(slow.count(), 1);
    assert!(reader.read_snapshot("0xabc").await.is_ok());
}

#[tokio::test(start_paused = true)]
async fn a_caller_that_gives_up_does_not_strand_the_others() {
    let (slow, reader) = cached(0);
    let half_a_second = Duration::from_millis(500);
    let abandoned = tokio::time::timeout(half_a_second, reader.read_snapshot("0xabc")).await;
    assert!(abandoned.is_err());
    assert!(reader.read_snapshot("0xabc").await.is_ok());
    assert_eq!(slow.count(), 1);
}

#[tokio::test(start_paused = true)]
async fn the_prewarmer_reads_at_once_then_every_interval_despite_failures() {
    let slow = Arc::new(Slow {
        failures: 1,
        ..Slow::default()
    });
    let task = tokio::spawn(keep_warm(slow.clone(), "0xabc".to_owned(), TTL));
    tokio::time::sleep(Duration::from_millis(1)).await;
    assert_eq!(slow.count(), 1);
    // Each round is the one-second read, then the interval.
    tokio::time::sleep(TTL).await;
    assert_eq!(slow.count(), 1);
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(slow.count(), 2);
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
}

#[tokio::test]
async fn the_sample_treasury_has_every_kind_of_holding() {
    let snapshot = SampleChainReader.read_snapshot("0xtreasury").await.unwrap();
    assert_eq!(snapshot.treasury_address, "0xtreasury");
    assert_eq!(snapshot.chain_id, 8453);
    assert_eq!(snapshot.token_balances.len(), 3);
    assert_eq!(snapshot.aave_positions.len(), 2);
    assert_eq!(snapshot.uniswap_positions.len(), 2);
    assert_eq!(snapshot.total_usd_value().to_string(), "4405015.59");
}

#[tokio::test]
async fn the_real_reader_needs_its_provider_and_an_rpc_address() {
    let web3 = ("CHAIN_READER_PROVIDER", "web3py");
    for (vars, sample) in [
        (vec![], true),
        (vec![("BASE_RPC_URL", "http://127.0.0.1:1")], true),
        (vec![web3], true),
        (vec![web3, ("BASE_RPC_URL", "")], true),
        (vec![web3, ("BASE_RPC_URL", "http://127.0.0.1:1")], false),
    ] {
        let reader = chain::reader(&settings(&vars)).unwrap();
        let result = reader.read_snapshot("0xabc").await;
        assert_eq!(result.is_ok(), sample, "{vars:?}");
    }
}

#[test]
fn a_zero_ttl_is_rejected() {
    let error = chain::reader(&settings(&[("DAO_SNAPSHOT_TTL_S", "0")]));
    assert!(error.is_err());
}
