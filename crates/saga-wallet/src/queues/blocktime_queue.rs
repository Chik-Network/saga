use crate::{PeerState, SyncEvent, WalletError, WalletPeer};

use futures_util::{StreamExt, stream::FuturesUnordered};
use saga_database::Database;
use std::sync::Arc;
use std::time::Duration;
use tokio::{
    sync::{Mutex, mpsc},
    time::sleep,
};
use tracing::{error, info};

#[derive(Debug)]
#[allow(dead_code)]
pub struct BlockTimeQueue {
    db: Database,
    state: Arc<Mutex<PeerState>>,
    sync_sender: mpsc::Sender<SyncEvent>,
}

impl BlockTimeQueue {
    pub fn new(
        db: Database,
        state: Arc<Mutex<PeerState>>,
        sync_sender: mpsc::Sender<SyncEvent>,
    ) -> Self {
        Self {
            db,
            state,
            sync_sender,
        }
    }

    pub async fn start(mut self, delay: Duration) -> Result<(), WalletError> {
        let mut failures: u32 = 0;

        loop {
            // A slow link makes whole batches time out; asking again right away asks the same
            // busy peers for the same headers and buries the good responses underneath.
            let had_error = self.process_batch().await?;
            let wait = if had_error {
                failures = failures.saturating_add(1);
                retry_delay(delay, failures)
            } else {
                failures = 0;
                delay
            };
            sleep(wait).await;
        }
    }

    /// Looks up the next batch of block timestamps. Returns whether any lookup failed.
    async fn process_batch(&mut self) -> Result<bool, WalletError> {
        // Look for missing created timestamps, ordered by height highest to lowest.
        // Followed by spent timestamps, ordered by height highest to lowest.
        let peers = self.state.lock().await.peers();

        if peers.is_empty() {
            return Ok(false);
        }

        let limit = 5 * u32::try_from(peers.len())?;

        let heights = self.db.unsynced_blocks(limit).await?;

        if heights.is_empty() {
            return Ok(false);
        }

        info!("Looking up timestamps with heights: {heights:?}");

        let mut tasks = FuturesUnordered::new();
        let mut heights = heights.into_iter();

        for peer in peers {
            for _ in 0..5 {
                if let Some(height) = heights.next() {
                    tasks.push(self.fetch_block(peer.clone(), height));
                }
            }
        }

        let mut had_error = false;

        while let Some(result) = tasks.next().await {
            if let Err(error) = result {
                had_error = true;
                error!("Error fetching and processing blockinfo: {error}");
            }
        }

        self.sync_sender.send(SyncEvent::CoinsUpdated).await.ok();

        Ok(had_error)
    }

    async fn fetch_block(&self, peer: WalletPeer, height: u32) -> Result<(), WalletError> {
        match peer.block_timestamp(height).await {
            Ok((header_hash, timestamp)) => {
                self.db
                    .insert_block(height, header_hash, Some(timestamp.try_into()?), false)
                    .await?;
            }
            Err(error) => {
                error!("Failed to fetch block {height} timestamp: {error}");
                return Err(error);
            }
        }

        Ok(())
    }
}

/// How long to wait before retrying after `failures` failed batches in a row, doubling from
/// twice `delay` up to a minute.
fn retry_delay(delay: Duration, failures: u32) -> Duration {
    const MAX_RETRY_DELAY: Duration = Duration::from_secs(60);

    (delay * (1u32 << failures.min(6))).min(MAX_RETRY_DELAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_batches_are_retried_with_backoff() {
        let delay = Duration::from_secs(1);

        assert_eq!(retry_delay(delay, 1), Duration::from_secs(2));
        assert_eq!(retry_delay(delay, 2), Duration::from_secs(4));
        assert_eq!(retry_delay(delay, 3), Duration::from_secs(8));
        assert_eq!(retry_delay(delay, 5), Duration::from_secs(32));
        assert_eq!(retry_delay(delay, 6), Duration::from_secs(60));
        assert_eq!(retry_delay(delay, 40), Duration::from_secs(60));
    }
}
