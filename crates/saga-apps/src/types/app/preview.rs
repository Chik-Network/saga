use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{
    SagaAppIconView, SagaAppPackageManifest, SagaAppPackageManifestPreview, SagaAppUrl,
    UserSagaAppSource, normalized_non_empty_string, validate_network_permissions_for_source,
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UserSagaAppPendingUpdate {
    app_url: SagaAppUrl,
    manifest_hash: String,
    manifest: SagaAppPackageManifest,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SagaAppUrlPreview {
    app_url: SagaAppUrl,
    manifest_hash: String,
    manifest: SagaAppPackageManifestPreview,
    icon: Option<SagaAppIconView>,
}

impl UserSagaAppPendingUpdate {
    pub fn new(
        app_url: SagaAppUrl,
        manifest_hash: String,
        manifest: SagaAppPackageManifest,
    ) -> Self {
        Self {
            app_url,
            manifest_hash,
            manifest,
        }
    }

    pub fn app_url(&self) -> &SagaAppUrl {
        &self.app_url
    }

    pub fn manifest_hash(&self) -> &str {
        &self.manifest_hash
    }

    pub fn manifest(&self) -> &SagaAppPackageManifest {
        &self.manifest
    }
}

impl SagaAppUrlPreview {
    pub async fn new(
        app_url: &SagaAppUrl,
        manifest: SagaAppPackageManifestPreview,
        manifest_hash: String,
    ) -> anyhow::Result<Self> {
        if let Some(full_manifest) = manifest.full_manifest() {
            validate_network_permissions_for_source(
                full_manifest.permissions(),
                &UserSagaAppSource::Url {
                    app_url: app_url.clone(),
                },
            )?;
        }

        let icon = SagaAppIconView::from_url_preview(app_url, &manifest).await;

        Ok(Self {
            app_url: app_url.clone(),
            manifest_hash: normalized_non_empty_string(manifest_hash, "manifest hash")?,
            manifest,
            icon,
        })
    }

    pub async fn from_full_manifest(
        app_url: &SagaAppUrl,
        manifest: SagaAppPackageManifest,
        manifest_hash: String,
    ) -> anyhow::Result<Self> {
        Self::new(
            app_url,
            SagaAppPackageManifestPreview::Full { manifest },
            manifest_hash,
        )
        .await
    }

    pub async fn from_pending_update(pending: &UserSagaAppPendingUpdate) -> Self {
        let app_url = pending.app_url().clone();
        let icon = SagaAppIconView::from_url_manifest(&app_url, &pending.manifest().clone()).await;
        Self {
            app_url,
            manifest_hash: pending.manifest_hash().to_string(),
            manifest: SagaAppPackageManifestPreview::Full {
                manifest: pending.manifest().clone(),
            },
            icon,
        }
    }

    pub fn app_url(&self) -> &SagaAppUrl {
        &self.app_url
    }

    pub fn manifest_hash(&self) -> &str {
        &self.manifest_hash
    }

    pub fn manifest(&self) -> &SagaAppPackageManifestPreview {
        &self.manifest
    }

    pub fn full_manifest(&self) -> Option<&SagaAppPackageManifest> {
        self.manifest.full_manifest()
    }

    pub fn require_full_manifest(&self) -> anyhow::Result<&SagaAppPackageManifest> {
        self.full_manifest().ok_or_else(|| {
            anyhow::anyhow!(
                "manifest could not be fully parsed: {}",
                self.manifest
                    .parse_error()
                    .unwrap_or("unknown manifest parse error")
            )
        })
    }
}
