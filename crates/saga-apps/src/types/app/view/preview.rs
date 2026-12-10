use serde::Serialize;
use specta::Type;

use crate::{
    SagaAppPackageManifest, SagaAppUrl, SagaGrantedPermissions, SagaNetworkWhitelistEntry,
    SagaRequestedPermissions, UserBridgeCapability, UserSagaAppPendingUpdate,
    get_user_capability_definition,
};

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UserSagaAppPendingUpdateView {
    app_url: SagaAppUrl,
    manifest_hash: String,
    manifest: SagaAppPackageManifest,
    decision: UserSagaAppPendingUpdateDecisionView,
}

#[allow(clippy::struct_field_names)]
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UserSagaAppPendingUpdateDecisionReviewView {
    required_user_grantable_capabilities: Vec<UserBridgeCapability>,
    required_network_whitelist: Vec<SagaNetworkWhitelistEntry>,
    required_network_whitelist_by_network:
        std::collections::BTreeMap<String, Vec<SagaNetworkWhitelistEntry>>,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum UserSagaAppPendingUpdateDecisionView {
    Apply,
    Review(UserSagaAppPendingUpdateDecisionReviewView),
}

impl UserSagaAppPendingUpdateView {
    pub fn from_pending_update(
        value: &UserSagaAppPendingUpdate,
        active_grants: &SagaGrantedPermissions,
    ) -> Self {
        Self {
            app_url: value.app_url().clone(),
            manifest_hash: value.manifest_hash().to_string(),
            manifest: value.manifest().clone(),
            decision: UserSagaAppPendingUpdateDecisionView::from_pending_update(
                active_grants,
                value.manifest().permissions(),
            ),
        }
    }

    pub fn decision(&self) -> &UserSagaAppPendingUpdateDecisionView {
        &self.decision
    }
}

impl UserSagaAppPendingUpdateDecisionView {
    pub fn from_pending_update(
        active_grants: &SagaGrantedPermissions,
        pending_permissions: &SagaRequestedPermissions,
    ) -> Self {
        let required_user_grantable_capabilities = pending_permissions
            .capabilities()
            .required()
            .copied()
            .filter(|capability| {
                get_user_capability_definition(*capability)
                    .flags()
                    .user_grantable()
            })
            .filter(|capability| !active_grants.has_capability(*capability))
            .collect::<Vec<_>>();

        let required_network_whitelist = pending_permissions
            .network()
            .whitelist()
            .required()
            .filter(|entry| !active_grants.network().whitelist().contains(*entry))
            .cloned()
            .collect::<Vec<_>>();

        let required_network_whitelist_by_network = pending_permissions
            .network()
            .whitelist_by_network()
            .iter()
            .filter_map(|(network_id, requested_whitelist)| {
                let granted_entries = active_grants
                    .network()
                    .whitelist_by_network()
                    .get(network_id);

                let missing = requested_whitelist
                    .required()
                    .filter(|entry| {
                        !granted_entries.is_some_and(|entries| entries.contains(*entry))
                    })
                    .cloned()
                    .collect::<Vec<_>>();

                if missing.is_empty() {
                    None
                } else {
                    Some((network_id.clone(), missing))
                }
            })
            .collect::<std::collections::BTreeMap<_, _>>();

        if required_user_grantable_capabilities.is_empty()
            && required_network_whitelist.is_empty()
            && required_network_whitelist_by_network.is_empty()
        {
            Self::Apply
        } else {
            Self::Review(UserSagaAppPendingUpdateDecisionReviewView {
                required_user_grantable_capabilities,
                required_network_whitelist,
                required_network_whitelist_by_network,
            })
        }
    }

    pub fn is_review(&self) -> bool {
        matches!(self, Self::Review { .. })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::{
        SagaAppManifestFile, SagaAppManifestSagaVersion, SagaAppManifestVersion,
        SagaAppPackageManifestParts, SagaNetworkWhitelistEntry, SagaRequestedCapabilities,
        SagaRequestedNetworkPermissions, SagaRequestedNetworkWhitelist,
    };

    fn entry(scheme: &str, host: &str) -> SagaNetworkWhitelistEntry {
        SagaNetworkWhitelistEntry::new(scheme, host).unwrap()
    }

    fn manifest(permissions: SagaRequestedPermissions) -> SagaAppPackageManifest {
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

    #[test]
    fn pending_update_decision_reviews_new_required_network_specific_entries() {
        let old_permissions = SagaRequestedPermissions::empty();
        let active_grants =
            SagaGrantedPermissions::new(&old_permissions, [], [], BTreeMap::new()).unwrap();
        let required_entry = entry("https", "mainnet-required.example.com");
        let pending_permissions = SagaRequestedPermissions::new(
            SagaRequestedNetworkPermissions::new(
                [],
                [],
                [(
                    "mainnet".to_string(),
                    SagaRequestedNetworkWhitelist::new([required_entry.clone()], []),
                )],
            )
            .unwrap(),
            SagaRequestedCapabilities::empty(),
        )
        .unwrap();

        let pending = UserSagaAppPendingUpdate::new(
            SagaAppUrl::parse("https://example.com/app/manifest.json").unwrap(),
            "manifest-hash".to_string(),
            manifest(pending_permissions),
        );

        let view = UserSagaAppPendingUpdateView::from_pending_update(&pending, &active_grants);

        let UserSagaAppPendingUpdateDecisionView::Review(review) = view.decision() else {
            panic!("expected pending update to require review");
        };

        assert!(review.required_user_grantable_capabilities.is_empty());
        assert!(review.required_network_whitelist.is_empty());
        assert_eq!(
            review
                .required_network_whitelist_by_network
                .get("mainnet")
                .unwrap(),
            &vec![required_entry]
        );
    }
}
