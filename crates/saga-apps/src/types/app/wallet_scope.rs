use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SagaAppWalletScope {
    AllWallets,
    SelectedWallets { fingerprints: Vec<u32> },
}

impl Default for SagaAppWalletScope {
    fn default() -> Self {
        Self::SelectedWallets {
            fingerprints: vec![],
        }
    }
}
