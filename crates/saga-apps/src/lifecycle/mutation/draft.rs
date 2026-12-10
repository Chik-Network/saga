use crate::{SagaApp, SagaAppStorage, SagaGrantedPermissions};

#[derive(Debug)]
pub(crate) struct AppMutationDraft {
    app: SagaApp,
}

impl AppMutationDraft {
    pub(crate) fn new(app: SagaApp) -> Self {
        Self { app }
    }

    pub(crate) fn app(&self) -> &SagaApp {
        &self.app
    }

    pub(crate) fn app_mut(&mut self) -> &mut SagaApp {
        &mut self.app
    }

    pub(crate) fn replace_storage_and_origin(
        &mut self,
        storage: SagaAppStorage,
        origin_id: impl Into<String>,
        origin_tainted: bool,
    ) -> anyhow::Result<()> {
        self.app
            .common_mut()
            .replace_storage_and_origin(storage, origin_id, origin_tainted)
    }

    pub(crate) fn mark_origin_webview_storage_may_contain_secrets(&mut self) -> anyhow::Result<()> {
        self.app
            .common_mut()
            .mark_origin_webview_storage_may_contain_secrets()
    }

    pub(crate) fn update_permissions(
        &mut self,
        granted_permissions: &SagaGrantedPermissions,
    ) -> anyhow::Result<()> {
        self.app
            .common_mut()
            .update_permissions(granted_permissions)
    }
}
