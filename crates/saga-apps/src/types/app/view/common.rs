use anyhow::Context;
use serde::Serialize;
use specta::Type;
use url::Url;

use crate::{
    SagaAppCommon, SagaAppIdentity, SagaAppPackageManifest, SagaAppPackageManifestPreview,
    SagaAppSnapshotView, SagaAppUrl, SagaAppWalletScope, SagaGrantedPermissionsView,
    security::get_with_ssrf_guard,
};

const MAX_REMOTE_ICON_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SagaAppIdentityView {
    id: String,
    origin_id: String,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SagaAppCommonView {
    identity: SagaAppIdentityView,
    granted_permissions: SagaGrantedPermissionsView,
    wallet_scope: SagaAppWalletScope,
    active_snapshot: SagaAppSnapshotView,
    icon: Option<SagaAppIconView>,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SagaAppIconView {
    mime: String,
    bytes: Vec<u8>,
}

impl From<&SagaAppCommon> for SagaAppCommonView {
    fn from(common: &SagaAppCommon) -> Self {
        Self {
            identity: common.identity().into(),
            active_snapshot: common.active_snapshot().into(),
            granted_permissions: common.granted_permissions().into(),
            wallet_scope: common.wallet_scope().clone(),
            icon: SagaAppIconView::from_common(common),
        }
    }
}

impl From<&SagaAppIdentity> for SagaAppIdentityView {
    fn from(value: &SagaAppIdentity) -> Self {
        Self {
            id: value.id().to_string(),
            origin_id: value.origin_id().to_string(),
        }
    }
}

impl SagaAppIconView {
    pub(crate) fn from_common(common: &SagaAppCommon) -> Option<Self> {
        let icon_path = common.active_snapshot().manifest().icon()?;
        Self::from_common_file(common, icon_path)
    }

    pub(crate) fn author_avatar_from_common(common: &SagaAppCommon) -> Option<Self> {
        let avatar_path = common.active_snapshot().manifest().author()?.avatar()?;

        Self::from_common_file(common, avatar_path)
    }

    fn from_common_file(common: &SagaAppCommon, path: &str) -> Option<Self> {
        let file_path = common.active_snapshot().resolve_file_path(path).ok()?;

        Self::from_file_path(&file_path)
    }

    pub(crate) fn from_file_path(file_path: &std::path::Path) -> Option<Self> {
        let bytes = std::fs::read(file_path).ok()?;
        let mime = mime_guess::from_path(file_path)
            .first_or_octet_stream()
            .essence_str()
            .to_string();

        Some(Self { mime, bytes })
    }

    pub(crate) async fn from_url_manifest(
        base: &SagaAppUrl,
        manifest: &SagaAppPackageManifest,
    ) -> Option<Self> {
        let icon_path = manifest.icon()?;
        Self::from_url(base, icon_path).await
    }

    pub async fn from_url_preview(
        base: &SagaAppUrl,
        preview: &SagaAppPackageManifestPreview,
    ) -> Option<Self> {
        match preview {
            SagaAppPackageManifestPreview::Full { manifest } => {
                Self::from_url_manifest(base, manifest).await
            }
            SagaAppPackageManifestPreview::Partial {
                manifest_header, ..
            } => {
                let icon_path = manifest_header.icon.as_deref()?;

                Self::from_url(base, icon_path).await
            }
        }
    }

    async fn from_url(base: &SagaAppUrl, icon_path: &str) -> Option<Self> {
        let base_url = Url::parse(base.as_str()).ok()?;
        let resolved = base_url.join(icon_path).ok()?;

        let resp = get_with_ssrf_guard(resolved.as_str()).await.ok()?;
        if !resp.status().is_success() {
            return None;
        }

        let mime = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_string();

        let bytes = read_remote_icon_bytes(resp).await.ok()?;

        Some(Self { mime, bytes })
    }
}

async fn read_remote_icon_bytes(mut resp: reqwest::Response) -> anyhow::Result<Vec<u8>> {
    if let Some(content_length) = resp.content_length() {
        ensure_remote_icon_size(content_length)?;
    }

    let mut bytes = Vec::with_capacity(usize::try_from(MAX_REMOTE_ICON_BYTES).unwrap_or(0));
    let mut received = 0u64;

    while let Some(chunk) = resp
        .chunk()
        .await
        .context("failed to read remote icon body")?
    {
        let chunk_len = u64::try_from(chunk.len()).context("remote icon chunk too large")?;

        received = received
            .checked_add(chunk_len)
            .context("remote icon body size overflow")?;

        ensure_remote_icon_size(received)?;
        bytes.extend_from_slice(&chunk);
    }

    Ok(bytes)
}

fn ensure_remote_icon_size(size: u64) -> anyhow::Result<()> {
    if size > MAX_REMOTE_ICON_BYTES {
        anyhow::bail!("remote app icon exceeds maximum size {MAX_REMOTE_ICON_BYTES}");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_icon_size_accepts_limit() {
        ensure_remote_icon_size(MAX_REMOTE_ICON_BYTES).unwrap();
    }

    #[test]
    fn remote_icon_size_rejects_over_limit() {
        let err = ensure_remote_icon_size(MAX_REMOTE_ICON_BYTES + 1)
            .expect_err("oversized remote icon must be rejected");

        assert!(
            err.to_string().contains("remote app icon exceeds"),
            "unexpected error: {err}"
        );
    }
}
