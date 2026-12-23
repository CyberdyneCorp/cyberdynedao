//! Reading the DAO treasury from the chain, cached.

mod sample;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use cyberdyne_domain::dao_treasury::{ChainReader, TreasuryError, TreasurySnapshot};
use futures_util::FutureExt;
use futures_util::future::{BoxFuture, Shared};
use tokio::time::Instant;

use crate::settings::{ChainReaderProvider, Settings, SettingsError};
pub use sample::SampleChainReader;

pub fn reader(settings: &Settings) -> Result<Arc<dyn ChainReader>, SettingsError> {
    // Zero would also make `keep_warm` spin.
    if settings.dao_snapshot_ttl_s == 0 {
        return Err(SettingsError::Invalid {
            name: "DAO_SNAPSHOT_TTL_S",
            reason: "must be positive".to_owned(),
        });
    }
    let has_rpc = settings
        .base_rpc_url
        .as_deref()
        .is_some_and(|url| !url.is_empty());
    let inner: Arc<dyn ChainReader> = match settings.chain_reader_provider {
        ChainReaderProvider::Web3 if has_rpc => Arc::new(UnimplementedChainReader),
        _ => Arc::new(SampleChainReader),
    };
    let ttl = Duration::from_secs(settings.dao_snapshot_ttl_s);
    Ok(Arc::new(CachingChainReader::new(inner, ttl)))
}

/// Selected by `CHAIN_READER_PROVIDER=web3py`. The treasury is not deployed, so there is
/// nothing to read yet, and saying so is better than showing sample money.
pub struct UnimplementedChainReader;

#[async_trait]
impl ChainReader for UnimplementedChainReader {
    async fn read_snapshot(&self, _: &str) -> Result<TreasurySnapshot, TreasuryError> {
        Err(TreasuryError::ChainRead(
            "Web3PyChainReader is scaffolded but not implemented yet — \
             set CHAIN_READER_PROVIDER=fake until the real DAO multisig is registered"
                .to_owned(),
        ))
    }
}

type SnapshotResult = Result<TreasurySnapshot, TreasuryError>;

struct Read {
    started: Instant,
    result: Shared<BoxFuture<'static, SnapshotResult>>,
}

impl Read {
    /// Still running, or succeeded recently. Failures are shared with those already waiting,
    /// but not kept.
    fn is_usable(&self, ttl: Duration) -> bool {
        match self.result.peek() {
            None => true,
            Some(Ok(_)) => self.started.elapsed() < ttl,
            Some(Err(_)) => false,
        }
    }
}

/// Keeps each address's last snapshot for a while. Callers that arrive during a read share it.
pub struct CachingChainReader {
    inner: Arc<dyn ChainReader>,
    ttl: Duration,
    reads: Mutex<HashMap<String, Read>>,
}

impl CachingChainReader {
    pub fn new(inner: Arc<dyn ChainReader>, ttl: Duration) -> Self {
        Self {
            inner,
            ttl,
            reads: Mutex::default(),
        }
    }

    fn current_read(&self, address: &str) -> Shared<BoxFuture<'static, SnapshotResult>> {
        let key = address.to_lowercase();
        let mut reads = self.reads.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(read) = reads.get(&key).filter(|read| read.is_usable(self.ttl)) {
            return read.result.clone();
        }
        let (inner, address) = (self.inner.clone(), address.to_owned());
        let result = async move { inner.read_snapshot(&address).await }
            .boxed()
            .shared();
        let read = Read {
            started: Instant::now(),
            result: result.clone(),
        };
        reads.insert(key, read);
        result
    }
}

#[async_trait]
impl ChainReader for CachingChainReader {
    async fn read_snapshot(&self, treasury_address: &str) -> SnapshotResult {
        self.current_read(treasury_address).await
    }
}

/// Reads the treasury forever, once per `interval`, so that requests find it cached. Failures
/// are logged; the next request or round reads again.
pub async fn keep_warm(reader: Arc<dyn ChainReader>, treasury_address: String, interval: Duration) {
    loop {
        if let Err(error) = reader.read_snapshot(&treasury_address).await {
            tracing::warn!(%error, "treasury snapshot prewarm failed; will retry");
        }
        tokio::time::sleep(interval).await;
    }
}
