use serde::Serialize;
use specta::Type;

use crate::{SagaAppPackageManifest, SagaAppSnapshot};

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SagaAppSnapshotView {
    manifest: SagaAppPackageManifest,
}

impl From<&SagaAppSnapshot> for SagaAppSnapshotView {
    fn from(value: &SagaAppSnapshot) -> Self {
        Self {
            manifest: value.manifest().clone(),
        }
    }
}
