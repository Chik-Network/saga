use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use specta::Type;
use tokio::sync::OwnedMutexGuard;

use crate::{
    BridgeCapability, SagaAppCommon, SagaAppCommonRaw, SagaAppCompatibility, SagaAppIconView,
    SagaAppIdentity, SagaAppManifestRecoveryHeaderV0, SagaAppSnapshot, SagaAppStorage, SagaAppUrl,
    SagaAppWalletScope, SagaGrantedPermissions, SagaGrantedSystemPermissions,
    SagaRequestedPermissions, SharedRuntime, SystemSagaApp, UserSagaAppPendingUpdate,
    UserSagaAppPendingUpdateView,
};

#[derive(Debug)]
pub struct ResolvedStoppedApp {
    app: SharedSagaApp,
    _guard: OwnedMutexGuard<()>,
}

#[derive(Debug)]
pub struct ResolvedRunningApp {
    runtime: SharedRuntime,
}

impl ResolvedStoppedApp {
    pub fn new(app: SharedSagaApp, _guard: OwnedMutexGuard<()>) -> Self {
        Self { app, _guard }
    }

    pub fn with_app<T>(&self, f: impl FnOnce(&SharedSagaApp) -> T) -> T {
        f(&self.app)
    }

    /// Returns the app without releasing its per-app operation lock.
    pub fn into_app_and_guard(self) -> (SharedSagaApp, OwnedMutexGuard<()>) {
        (self.app, self._guard)
    }
}

impl ResolvedRunningApp {
    pub fn new(runtime: SharedRuntime) -> Self {
        Self { runtime }
    }

    pub fn runtime(&self) -> SharedRuntime {
        self.runtime.clone()
    }

    pub fn with_app<T>(&self, f: impl FnOnce(&SharedSagaApp) -> T) -> T {
        let app = self.runtime.app();
        f(&app)
    }

    #[allow(clippy::wrong_self_convention)]
    pub fn into_app(&self) -> SharedSagaApp {
        self.runtime.app().clone()
    }
}

#[derive(Debug)]
pub enum ResolvedApp {
    Stopped(ResolvedStoppedApp),
    Running(ResolvedRunningApp),
}

impl ResolvedApp {
    pub fn with_app<T>(&self, f: impl FnOnce(&SharedSagaApp) -> T) -> T {
        match self {
            Self::Stopped(stopped) => stopped.with_app(f),
            Self::Running(running) => running.with_app(f),
        }
    }

    pub fn clone_app_for_operation(&self) -> SharedSagaApp {
        match self {
            Self::Stopped(stopped) => stopped.app.clone(),
            Self::Running(running) => running.runtime.app(),
        }
    }
}

#[derive(Debug)]
pub struct SharedSagaApp {
    inner: Arc<parking_lot::RwLock<SagaApp>>,
}

impl SharedSagaApp {
    pub(crate) fn new(app: SagaApp) -> Self {
        Self {
            inner: Arc::new(parking_lot::RwLock::new(app)),
        }
    }

    pub(crate) fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }

    pub(crate) fn replace_committed(&self, next: SagaApp) {
        let mut app = self.inner.write();
        *app = next;
    }

    pub(crate) fn should_review_pending_update(&self) -> bool {
        self.with(|saga_app| {
            let Some(user_app) = saga_app.as_user() else {
                return false;
            };

            user_app.pending_update().is_some_and(|pending| {
                UserSagaAppPendingUpdateView::from_pending_update(
                    pending,
                    user_app.common().granted_permissions(),
                )
                .decision()
                .is_review()
            })
        })
    }

    pub(crate) fn runtime_can_persist_secrets(&self) -> bool {
        self.with(|app| {
            app.common().has_secret_access() && app.common().has_persistent_webview_storage()
        })
    }

    pub(crate) fn with<T>(&self, f: impl FnOnce(&SagaApp) -> T) -> T {
        let app = self.inner.read();
        f(&app)
    }

    pub(crate) fn try_with<T, E>(&self, f: impl FnOnce(&SagaApp) -> Result<T, E>) -> Result<T, E> {
        let app = self.inner.read();
        f(&app)
    }

    pub fn is_user_app(&self) -> bool {
        self.with(SagaApp::is_user)
    }

    pub fn is_system_app(&self) -> bool {
        self.with(SagaApp::is_system)
    }

    pub fn is_wallet_in_scope(&self, fingerprint: u32) -> bool {
        self.with(|app| app.common().is_wallet_in_scope(fingerprint))
    }

    pub(crate) fn id(&self) -> String {
        self.with(|app| app.id().to_string())
    }

    pub(crate) fn name(&self) -> String {
        self.with(|app| app.name().to_string())
    }

    pub(crate) fn origin_id(&self) -> String {
        self.with(|app| app.origin_id().to_string())
    }

    pub(crate) fn is_capability_granted(&self, capability: BridgeCapability) -> bool {
        self.with(|app| match capability {
            BridgeCapability::User(capability) => {
                app.granted_permissions().has_capability(capability)
            }

            BridgeCapability::System(capability) => app
                .system_granted_permissions()
                .is_some_and(|permissions| permissions.capabilities().contains(&capability)),
        })
    }

    pub(crate) fn webview_label(&self) -> String {
        self.with(|app| {
            if app.is_system() {
                format!("system-app-{}", app.id())
            } else {
                format!("app-{}", app.id())
            }
        })
    }

    pub(crate) fn webview_label_matches(&self, label: &str) -> bool {
        let app_id = self.id();

        if let Some(extracted_app_id) = label.strip_prefix("app-") {
            return self.is_user_app() && extracted_app_id == app_id;
        }

        if let Some(extracted_app_id) = label.strip_prefix("system-app-") {
            return self.is_system_app() && extracted_app_id == app_id;
        }

        false
    }
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum SagaApp {
    System(SystemSagaApp),
    User(UserSagaApp),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum UserSagaAppSource {
    Zip,
    Url { app_url: SagaAppUrl },
}

#[derive(Debug, Serialize)]
pub struct UserSagaApp {
    common: SagaAppCommon,
    source: UserSagaAppSource,
    pending_update: Option<UserSagaAppPendingUpdate>,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CorruptedInstalledSagaApp {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<SagaAppIconView>,

    app_dir: String,
    error: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    manifest_header: Option<SagaAppManifestRecoveryHeaderV0>,

    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<UserSagaAppSource>,

    #[serde(skip_serializing_if = "Option::is_none")]
    compatibility: Option<SagaAppCompatibility>,
}

/// Durable state that remains usable when the active snapshot manifest cannot
/// be deserialized. It is intentionally separate from `UserSagaApp`: callers
/// must not launch it, but can use it to safely discover and apply a repair
/// update without replacing storage, wallet scope, grants, or origin state.
#[derive(Debug)]
pub(crate) struct RecoverableUserSagaApp {
    identity: SagaAppIdentity,
    source: UserSagaAppSource,
    granted_permissions: SagaGrantedPermissions,
    storage: SagaAppStorage,
    origin_webview_storage_may_contain_secrets: bool,
    wallet_scope: SagaAppWalletScope,
    active_snapshot_dir: String,
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum ListedSagaApp {
    User(UserSagaApp),
    System(SystemSagaApp),
    Corrupted(CorruptedInstalledSagaApp),
}

impl UserSagaApp {
    pub(crate) fn new_installed(common: SagaAppCommon, source: UserSagaAppSource) -> Self {
        Self {
            common,
            source,
            pending_update: None,
        }
    }

    pub(crate) fn load_persisted(
        common: SagaAppCommon,
        source: UserSagaAppSource,
        pending_update: Option<UserSagaAppPendingUpdate>,
    ) -> Self {
        Self {
            common,
            source,
            pending_update,
        }
    }

    pub(crate) fn clone_durable(&self) -> Self {
        Self {
            common: self.common.clone_durable(),
            source: self.source.clone(),
            pending_update: self.pending_update.clone(),
        }
    }

    pub(crate) fn set_pending_update(
        &mut self,
        pending_update: Option<UserSagaAppPendingUpdate>,
    ) -> anyhow::Result<()> {
        if let Some(pending_update) = &pending_update {
            crate::validate_network_permissions_for_source(
                pending_update.manifest().permissions(),
                &self.source,
            )?;
        }

        self.pending_update = pending_update;
        Ok(())
    }

    pub(crate) fn common(&self) -> &SagaAppCommon {
        &self.common
    }

    pub(crate) fn common_mut(&mut self) -> &mut SagaAppCommon {
        &mut self.common
    }

    pub(crate) fn source(&self) -> &UserSagaAppSource {
        &self.source
    }

    pub(crate) fn pending_update(&self) -> Option<&UserSagaAppPendingUpdate> {
        self.pending_update.as_ref()
    }
}

impl SagaApp {
    pub(crate) fn is_user(&self) -> bool {
        matches!(self, Self::User(_))
    }

    pub(crate) fn is_system(&self) -> bool {
        matches!(self, Self::System(_))
    }

    pub(crate) fn common(&self) -> &SagaAppCommon {
        match self {
            Self::System(app) => app.common(),
            Self::User(app) => app.common(),
        }
    }

    pub(crate) fn common_mut(&mut self) -> &mut SagaAppCommon {
        match self {
            Self::System(app) => app.common_mut(),
            Self::User(app) => app.common_mut(),
        }
    }

    pub(crate) fn clone_for_rollback(&self) -> anyhow::Result<Self> {
        match self {
            Self::User(app) => Ok(Self::User(app.clone_durable())),
            Self::System(_) => {
                anyhow::bail!("system apps are immutable")
            }
        }
    }

    pub(crate) fn apply_update(
        &mut self,
        pending: &UserSagaAppPendingUpdate,
        granted_permissions: SagaGrantedPermissions,
        snapshot: SagaAppSnapshot,
    ) -> anyhow::Result<()> {
        let Self::User(app) = self else {
            anyhow::bail!("system app cannot receive user update");
        };

        app.common_mut()
            .apply_update(pending, granted_permissions, snapshot)
            .map_err(|err| anyhow::anyhow!("failed to apply app update: {err}"))?;

        app.set_pending_update(None)?;

        Ok(())
    }

    pub(crate) fn id(&self) -> &str {
        self.common().id()
    }

    pub(crate) fn origin_id(&self) -> &str {
        self.common().origin_id()
    }

    pub(crate) fn name(&self) -> &str {
        self.common().name()
    }

    pub(crate) fn version(&self) -> &str {
        self.common().version()
    }

    pub(crate) fn app_path(&self) -> PathBuf {
        self.common().app_path()
    }

    pub(crate) fn entry_file(&self) -> String {
        self.common().entry_file().to_string()
    }

    pub(crate) fn requested_permissions(&self) -> &SagaRequestedPermissions {
        self.common().requested_permissions()
    }

    pub(crate) fn granted_permissions(&self) -> &SagaGrantedPermissions {
        self.common().granted_permissions()
    }

    pub(crate) fn system_granted_permissions(&self) -> Option<&SagaGrantedSystemPermissions> {
        match self {
            Self::System(app) => Some(app.system_granted_permissions()),
            Self::User(_) => None,
        }
    }

    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "windows"))]
    pub(crate) fn storage(&self) -> &SagaAppStorage {
        self.common().storage()
    }

    pub(crate) fn active_snapshot(&self) -> &SagaAppSnapshot {
        self.common().active_snapshot()
    }

    pub(crate) fn set_pending_update(
        &mut self,
        pending_update: Option<UserSagaAppPendingUpdate>,
    ) -> anyhow::Result<()> {
        match self {
            Self::User(app) => app.set_pending_update(pending_update),
            Self::System(_) => anyhow::bail!("system app cannot have pending user update"),
        }
    }

    pub(crate) fn as_user(&self) -> Option<&UserSagaApp> {
        match self {
            Self::User(app) => Some(app),
            Self::System(_) => None,
        }
    }
}

impl CorruptedInstalledSagaApp {
    pub(crate) fn new(
        id: impl Into<String>,
        app_dir: impl Into<String>,
        error: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            icon: None,
            app_dir: app_dir.into(),
            error: error.into(),
            manifest_header: None,
            source: None,
            compatibility: None,
        }
    }

    pub(crate) fn with_icon(mut self, icon: Option<SagaAppIconView>) -> Self {
        self.icon = icon;
        self
    }

    pub(crate) fn with_manifest_header(
        mut self,
        manifest_header: Option<SagaAppManifestRecoveryHeaderV0>,
    ) -> Self {
        self.manifest_header = manifest_header;
        self
    }

    pub(crate) fn with_source(mut self, source: Option<UserSagaAppSource>) -> Self {
        self.source = source;
        self
    }

    pub(crate) fn with_evaluated_compatibility(
        mut self,
        current_version: &semver::Version,
    ) -> Self {
        self.compatibility = self
            .manifest_header
            .as_ref()
            .and_then(|header| header.saga_version.as_ref())
            .map(|saga_version| SagaAppCompatibility::evaluate(current_version, saga_version));
        self
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn source(&self) -> Option<&UserSagaAppSource> {
        self.source.as_ref()
    }
}

impl RecoverableUserSagaApp {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        identity: SagaAppIdentity,
        source: UserSagaAppSource,
        granted_permissions: SagaGrantedPermissions,
        storage: SagaAppStorage,
        origin_webview_storage_may_contain_secrets: bool,
        wallet_scope: SagaAppWalletScope,
        active_snapshot_dir: impl Into<String>,
    ) -> Self {
        Self {
            identity,
            source,
            granted_permissions,
            storage,
            origin_webview_storage_may_contain_secrets,
            wallet_scope,
            active_snapshot_dir: active_snapshot_dir.into(),
        }
    }

    pub(crate) fn app_dir(&self) -> &str {
        self.identity.app_dir()
    }

    pub(crate) fn source(&self) -> &UserSagaAppSource {
        &self.source
    }

    pub(crate) fn granted_permissions(&self) -> &SagaGrantedPermissions {
        &self.granted_permissions
    }

    pub(crate) fn active_snapshot_dir(&self) -> &str {
        &self.active_snapshot_dir
    }

    pub(crate) fn repair(
        self,
        granted_permissions: SagaGrantedPermissions,
        snapshot: SagaAppSnapshot,
    ) -> anyhow::Result<UserSagaApp> {
        self.into_user_app(granted_permissions, snapshot, None)
    }

    pub(crate) fn restore(
        self,
        snapshot: SagaAppSnapshot,
        pending_update: Option<UserSagaAppPendingUpdate>,
    ) -> anyhow::Result<UserSagaApp> {
        let granted_permissions = self.granted_permissions.clone();
        self.into_user_app(granted_permissions, snapshot, pending_update)
    }

    fn into_user_app(
        self,
        granted_permissions: SagaGrantedPermissions,
        snapshot: SagaAppSnapshot,
        pending_update: Option<UserSagaAppPendingUpdate>,
    ) -> anyhow::Result<UserSagaApp> {
        let common = SagaAppCommon::from_persisted_parts(
            self.identity,
            granted_permissions,
            self.storage,
            self.origin_webview_storage_may_contain_secrets,
            snapshot,
            self.wallet_scope,
        )?;

        Ok(UserSagaApp::load_persisted(
            common,
            self.source,
            pending_update,
        ))
    }
}

impl UserSagaApp {
    pub(crate) fn into_saga_app(self) -> SagaApp {
        SagaApp::User(self)
    }
}

#[derive(Debug, Deserialize)]
struct UserSagaAppRaw {
    common: SagaAppCommonRaw,
    source: UserSagaAppSource,

    #[serde(default)]
    pending_update: Option<UserSagaAppPendingUpdate>,
}

impl<'de> Deserialize<'de> for UserSagaApp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = UserSagaAppRaw::deserialize(deserializer)?;

        let common: SagaAppCommon = raw.common.try_into().map_err(serde::de::Error::custom)?;

        crate::validate_network_permissions_for_source(common.requested_permissions(), &raw.source)
            .map_err(serde::de::Error::custom)?;

        if let Some(pending_update) = &raw.pending_update {
            crate::validate_network_permissions_for_source(
                pending_update.manifest().permissions(),
                &raw.source,
            )
            .map_err(serde::de::Error::custom)?;
        }

        Ok(UserSagaApp::load_persisted(
            common,
            raw.source,
            raw.pending_update,
        ))
    }
}

impl UserSagaAppSource {
    pub(crate) fn allows_http_network_permissions(&self) -> bool {
        matches!(self, Self::Url { app_url } if app_url.is_loopback())
    }
}

#[cfg(test)]
impl UserSagaAppSource {
    pub(crate) fn url(app_url: impl AsRef<str>) -> anyhow::Result<Self> {
        let app_url = SagaAppUrl::parse(app_url.as_ref())?;
        Ok(Self::Url { app_url })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::sync::Arc;

    use tempfile::{TempDir, tempdir};
    use tokio::sync::Mutex;

    use super::*;
    use crate::{
        SagaAppIdentity, SagaAppManifestFile, SagaAppManifestSagaVersion, SagaAppManifestVersion,
        SagaAppPackageManifest, SagaAppPackageManifestParts, SagaAppWalletScope,
        SagaGrantedPermissions, SagaRequestedCapabilities, SagaRequestedNetworkPermissions,
        UserBridgeCapability,
    };

    fn test_manifest(
        snapshot_dir: &std::path::Path,
        permissions: SagaRequestedPermissions,
    ) -> SagaAppPackageManifest {
        fs::create_dir_all(snapshot_dir).unwrap();
        fs::write(snapshot_dir.join("index.html"), "x").unwrap();

        SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version: SagaAppManifestVersion(0),
            name: "test app".to_string(),
            icon: None,
            saga_version: SagaAppManifestSagaVersion {
                min: "0.0.0".to_string(),
                tested_max: None,
            },
            version: "1.0.0".to_string(),
            permissions,
            files: vec![SagaAppManifestFile::new("index.html", "a".repeat(64), 1).unwrap()],
            entry: Some("index.html".to_string()),
            author: None,
            donation: None,
        })
        .unwrap()
    }

    fn test_app() -> (SharedSagaApp, TempDir) {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("index.html"), "x").unwrap();

        let requested_permissions = SagaRequestedPermissions::default();
        let manifest = SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version: SagaAppManifestVersion(0),
            name: "test app".to_string(),
            icon: None,
            saga_version: SagaAppManifestSagaVersion {
                min: "0.0.0".to_string(),
                tested_max: None,
            },
            version: "1.0.0".to_string(),
            permissions: requested_permissions.clone(),
            files: vec![SagaAppManifestFile::new("index.html", "a".repeat(64), 1).unwrap()],
            entry: Some("index.html".to_string()),
            author: None,
            donation: None,
        })
        .unwrap();
        let granted_permissions =
            SagaGrantedPermissions::new(&requested_permissions, [], [], BTreeMap::new()).unwrap();
        let snapshot =
            SagaAppSnapshot::new("hash", dir.path().to_string_lossy(), manifest).unwrap();
        let common = SagaAppCommon::new(
            SagaAppIdentity::new("app-id", "origin-id", dir.path().to_string_lossy()).unwrap(),
            granted_permissions,
            SagaAppStorage::Unmanaged,
            snapshot,
            SagaAppWalletScope::AllWallets,
        )
        .unwrap();
        let app = UserSagaApp::new_installed(common, UserSagaAppSource::Zip);

        (SharedSagaApp::new(app.into_saga_app()), dir)
    }

    #[tokio::test]
    async fn stopped_app_guard_can_be_held_after_extracting_app() {
        let lock = Arc::new(Mutex::new(()));
        let guard = lock.clone().lock_owned().await;
        let (app, _dir) = test_app();
        let resolved = ResolvedStoppedApp::new(app, guard);

        let (_app, guard) = resolved.into_app_and_guard();

        assert!(lock.clone().try_lock_owned().is_err());
        drop(guard);
        assert!(lock.try_lock_owned().is_ok());
    }

    #[test]
    fn recovery_repair_preserves_durable_authority_and_clears_pending_update() {
        let dir = tempdir().unwrap();
        let snapshot_dir = dir.path().join("new-snapshot");
        let permissions = SagaRequestedPermissions::new(
            SagaRequestedNetworkPermissions::empty(),
            SagaRequestedCapabilities::new([], [UserBridgeCapability::StoragePersistentWebview]),
        )
        .unwrap();
        let manifest = test_manifest(&snapshot_dir, permissions.clone());
        let grants = SagaGrantedPermissions::new(
            &permissions,
            [UserBridgeCapability::StoragePersistentWebview],
            [],
            BTreeMap::new(),
        )
        .unwrap();
        let source = UserSagaAppSource::url("https://example.com/app/").unwrap();
        let storage = SagaAppStorage::WindowsProfile {
            directory_name: "profile-recovery-test".to_string(),
        };
        let wallet_scope = SagaAppWalletScope::SelectedWallets {
            fingerprints: vec![123, 456],
        };
        let recoverable = RecoverableUserSagaApp::new(
            SagaAppIdentity::new("app-id", "origin-id", dir.path().to_string_lossy()).unwrap(),
            source.clone(),
            grants.clone(),
            storage.clone(),
            true,
            wallet_scope.clone(),
            dir.path().join("old-snapshot").to_string_lossy(),
        );
        let snapshot =
            SagaAppSnapshot::new("new-hash", snapshot_dir.to_string_lossy(), manifest).unwrap();

        let repaired = recoverable.repair(grants.clone(), snapshot).unwrap();
        let common = repaired.common();

        assert_eq!(common.id(), "app-id");
        assert_eq!(common.origin_id(), "origin-id");
        assert_eq!(common.app_dir(), dir.path().to_string_lossy());
        assert_eq!(common.storage(), &storage);
        assert_eq!(common.wallet_scope(), &wallet_scope);
        assert_eq!(common.granted_permissions(), &grants);
        assert!(common.origin_webview_storage_may_contain_secrets());
        assert_eq!(repaired.source(), &source);
        assert!(repaired.pending_update().is_none());
    }
}
