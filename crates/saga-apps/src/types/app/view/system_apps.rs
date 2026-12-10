use serde::Serialize;
use specta::Type;

use crate::{SagaAppCommonView, SagaGrantedSystemPermissionsView, SystemSagaApp};

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SystemSagaAppView {
    common: SagaAppCommonView,
    system_granted_permissions: SagaGrantedSystemPermissionsView,
}

impl From<&SystemSagaApp> for SystemSagaAppView {
    fn from(value: &SystemSagaApp) -> Self {
        Self {
            common: value.common().into(),
            system_granted_permissions: value.system_granted_permissions().into(),
        }
    }
}
