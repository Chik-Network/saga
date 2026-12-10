use serde::Serialize;
use specta::Type;

use crate::{
    CorruptedInstalledSagaApp, ListedSagaApp, SagaApp, SagaAppCommonView, SharedSagaApp,
    SystemSagaAppView, UserSagaApp, UserSagaAppPendingUpdateView, UserSagaAppSource,
};

#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[allow(clippy::large_enum_variant)]
pub enum ListedSagaAppView {
    User(UserSagaAppView),
    System(SystemSagaAppView),
    Corrupted(CorruptedInstalledSagaApp),
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SagaAppView {
    System(SystemSagaAppView),
    User(UserSagaAppView),
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UserSagaAppView {
    common: SagaAppCommonView,
    source: UserSagaAppSource,

    #[serde(skip_serializing_if = "Option::is_none")]
    pending_update: Option<UserSagaAppPendingUpdateView>,
}

impl From<&SharedSagaApp> for SagaAppView {
    fn from(app: &SharedSagaApp) -> Self {
        app.with(|app| match app {
            SagaApp::User(app) => SagaAppView::User(app.into()),
            SagaApp::System(app) => SagaAppView::System(app.into()),
        })
    }
}

impl From<SharedSagaApp> for SagaAppView {
    fn from(app: SharedSagaApp) -> Self {
        (&app).into()
    }
}

impl From<&UserSagaApp> for UserSagaAppView {
    fn from(app: &UserSagaApp) -> Self {
        Self {
            common: app.common().into(),
            source: app.source().clone(),
            pending_update: app.pending_update().map(|pending| {
                UserSagaAppPendingUpdateView::from_pending_update(
                    pending,
                    app.common().granted_permissions(),
                )
            }),
        }
    }
}

impl From<UserSagaApp> for UserSagaAppView {
    fn from(app: UserSagaApp) -> Self {
        (&app).into()
    }
}

impl From<&ListedSagaApp> for ListedSagaAppView {
    fn from(value: &ListedSagaApp) -> Self {
        match value {
            ListedSagaApp::User(app) => ListedSagaAppView::User(app.into()),
            ListedSagaApp::System(app) => ListedSagaAppView::System(app.into()),
            ListedSagaApp::Corrupted(app) => ListedSagaAppView::Corrupted(app.clone()),
        }
    }
}

impl ListedSagaAppView {
    pub(crate) fn from_listed_with_current_version(
        value: &ListedSagaApp,
        current_version: &semver::Version,
    ) -> Self {
        match value {
            ListedSagaApp::User(app) => Self::User(app.into()),
            ListedSagaApp::System(app) => Self::System(app.into()),
            ListedSagaApp::Corrupted(app) => {
                Self::Corrupted(app.clone().with_evaluated_compatibility(current_version))
            }
        }
    }
}
