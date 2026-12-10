use serde::Serialize;
use specta::Type;

use crate::{SagaApp, SagaAppCommon, SagaGrantedSystemPermissions, SystemAppUsage};

#[derive(Debug, Clone, Serialize, Type, PartialEq, Eq)]
#[serde(tag = "kind")]
pub enum AppPresentation {
    Taskbar,
    Modal(AppModalPresentation),
}

#[derive(Debug, Clone, Serialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppModalPresentation {
    visible_over_app_ids: Vec<String>,
    visible_over_launchpad: bool,
    priority: i32,
}

#[derive(Debug)]
pub struct SystemSagaApp {
    common: SagaAppCommon,
    usage: SystemAppUsage,
    system_granted_permissions: SagaGrantedSystemPermissions,
}

impl SystemSagaApp {
    pub fn new(
        common: SagaAppCommon,
        usage: SystemAppUsage,
        system_granted_permissions: SagaGrantedSystemPermissions,
    ) -> Self {
        Self {
            common,
            usage,
            system_granted_permissions,
        }
    }

    pub fn into_saga_app(self) -> SagaApp {
        SagaApp::System(self)
    }

    pub fn common(&self) -> &SagaAppCommon {
        &self.common
    }

    pub fn common_mut(&mut self) -> &mut SagaAppCommon {
        &mut self.common
    }

    pub fn usage(&self) -> SystemAppUsage {
        self.usage
    }

    pub fn system_granted_permissions(&self) -> &SagaGrantedSystemPermissions {
        &self.system_granted_permissions
    }
}

impl AppModalPresentation {
    pub fn over_apps(app_ids: Vec<String>, priority: i32) -> Self {
        Self {
            visible_over_app_ids: app_ids,
            visible_over_launchpad: false,
            priority,
        }
    }

    pub fn over_app_and_launchpad(app_id: String, priority: i32) -> Self {
        Self {
            visible_over_app_ids: vec![app_id],
            visible_over_launchpad: true,
            priority,
        }
    }

    pub fn over_launchpad(priority: i32) -> Self {
        Self {
            visible_over_app_ids: vec![],
            visible_over_launchpad: true,
            priority,
        }
    }

    pub fn visible_over_app_ids(&self) -> Vec<String> {
        self.visible_over_app_ids.clone()
    }

    pub fn visible_over_launchpad(&self) -> bool {
        self.visible_over_launchpad
    }

    pub fn update_app_ids(&mut self, target_app_ids: Vec<String>) -> bool {
        if self.visible_over_app_ids == target_app_ids {
            return false;
        }

        self.visible_over_app_ids = target_app_ids;
        true
    }

    pub fn priority(&self) -> i32 {
        self.priority
    }
}
