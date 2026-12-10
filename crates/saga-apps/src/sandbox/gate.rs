use semver::Version;

use super::{AppLaunchGateResult, SandboxCapability, SandboxCapabilityStatus, SandboxState};
use crate::{
    SagaAppCompatibility, SagaAppCompatibilityStatus, SharedSagaApp, UserBridgeCapability,
};

fn capability_status(
    state: &SandboxState,
    capability: SandboxCapability,
) -> SandboxCapabilityStatus {
    match capability {
        SandboxCapability::StorageIsolationFromSaga => state.storage_isolation_from_saga.status,
        SandboxCapability::StoragePersistenceNormal => state.storage_persistence_normal.status,
        SandboxCapability::StorageNonPersistenceIncognito => {
            state.storage_non_persistence_incognito.status
        }
        SandboxCapability::NetworkAllowlistEnforced => state.network_allowlist_enforced.status,
    }
}

fn required_capabilities_for_app(app: &SharedSagaApp) -> Vec<SandboxCapability> {
    let mut caps = vec![
        SandboxCapability::StorageIsolationFromSaga,
        SandboxCapability::NetworkAllowlistEnforced,
    ];

    if app.is_capability_granted(UserBridgeCapability::StoragePersistentWebview.into()) {
        caps.push(SandboxCapability::StoragePersistenceNormal);
    } else {
        caps.push(SandboxCapability::StorageNonPersistenceIncognito);
    }

    caps
}

pub fn evaluate_app_launch_gate(
    app: &SharedSagaApp,
    effective: &SandboxState,
    current_saga_version: &Version,
) -> AppLaunchGateResult {
    if app.is_system_app() || app.id().starts_with("__saga_test_") {
        return AppLaunchGateResult {
            allowed: true,
            kind: "allowed".into(),
            capability: None,
            message: None,
        };
    }

    let compatibility = app.with(|app| {
        SagaAppCompatibility::evaluate(
            current_saga_version,
            app.common().active_manifest().saga_version(),
        )
    });

    let compatibility_warning = match compatibility.status() {
        SagaAppCompatibilityStatus::RequiresNewerSaga { minimum_version } => {
            return AppLaunchGateResult {
                allowed: false,
                kind: "requiresNewerSaga".into(),
                capability: None,
                message: Some(format!(
                    "This app requires Saga {minimum_version} or newer. You are running Saga {current_saga_version}."
                )),
            };
        }
        SagaAppCompatibilityStatus::Invalid { reason } => {
            return AppLaunchGateResult {
                allowed: false,
                kind: "invalidSagaVersion".into(),
                capability: None,
                message: Some(format!(
                    "This app has an invalid Saga version requirement: {reason}"
                )),
            };
        }
        SagaAppCompatibilityStatus::UntestedNewerSaga { tested_max_version } => Some(format!(
            "This app has only been tested through Saga {tested_max_version}. You are running Saga {current_saga_version}."
        )),
        SagaAppCompatibilityStatus::Compatible => None,
    };

    for capability in required_capabilities_for_app(app) {
        match capability_status(effective, capability) {
            SandboxCapabilityStatus::Passed => {}
            SandboxCapabilityStatus::Pending | SandboxCapabilityStatus::Running => {
                return AppLaunchGateResult {
                    allowed: false,
                    kind: "sandboxPending".into(),
                    capability: Some(capability),
                    message: Some(
                        "Apps are allowed to launch only when all required sandbox capabilities have passed."
                            .into(),
                    ),
                };
            }
            SandboxCapabilityStatus::Failed => {
                return AppLaunchGateResult {
                    allowed: false,
                    kind: "sandboxFailed".into(),
                    capability: Some(capability),
                    message: Some(
                        "Apps are blocked because a required sandbox capability failed.".into(),
                    ),
                };
            }
        }
    }

    match compatibility_warning {
        Some(message) => AppLaunchGateResult {
            allowed: true,
            kind: "sagaUntested".into(),
            capability: None,
            message: Some(message),
        },
        None => AppLaunchGateResult {
            allowed: true,
            kind: "allowed".into(),
            capability: None,
            message: None,
        },
    }
}
