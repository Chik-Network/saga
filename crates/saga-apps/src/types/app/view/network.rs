use serde::Serialize;
use specta::Type;

use crate::SagaNetworkWhitelistEntry;

#[derive(Debug, Clone, Serialize, Type, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct SagaNetworkWhitelistEntryView {
    scheme: String,
    host: String,
}

impl From<&SagaNetworkWhitelistEntry> for SagaNetworkWhitelistEntryView {
    fn from(entry: &SagaNetworkWhitelistEntry) -> Self {
        Self {
            scheme: entry.scheme().to_string(),
            host: entry.host().to_string(),
        }
    }
}
