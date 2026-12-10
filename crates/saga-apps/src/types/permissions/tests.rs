use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::{SagaNetworkWhitelistEntry, SagaRequestedNetworkWhitelist, UserBridgeCapability};

fn network_entry(scheme: &str, host: &str) -> SagaNetworkWhitelistEntry {
    SagaNetworkWhitelistEntry::new(scheme, host).unwrap()
}

fn requested_permissions() -> SagaRequestedPermissions {
    SagaRequestedPermissions::new(
        SagaRequestedNetworkPermissions::new(
            [network_entry("https", "required.example.com")],
            [network_entry("wss", "optional.example.com")],
            [(
                "mainnet".to_string(),
                SagaRequestedNetworkWhitelist::new(
                    [network_entry("https", "mainnet-required.example.com")],
                    [network_entry("https", "mainnet-optional.example.com")],
                ),
            )],
        )
        .unwrap(),
        SagaRequestedCapabilities::new(
            [],
            [
                UserBridgeCapability::WalletSendXch,
                UserBridgeCapability::StoragePersistentWebview,
            ],
        ),
    )
    .unwrap()
}

#[test]
fn granted_permissions_reject_unrequested_capability() {
    let requested = requested_permissions();

    let err = SagaGrantedPermissions::new(
        &requested,
        [UserBridgeCapability::WalletGetCoins],
        [],
        BTreeMap::new(),
    )
    .unwrap_err();

    assert!(err.to_string().contains("not requested in manifest"));
    assert!(
        err.to_string()
            .contains(UserBridgeCapability::WalletGetCoins.key())
    );
}

#[test]
fn with_capability_added_rejects_unrequested_capability() {
    let requested = requested_permissions();
    let granted = SagaGrantedPermissions::new(&requested, [], [], BTreeMap::new()).unwrap();

    let err = granted
        .with_capability_added(&requested, UserBridgeCapability::WalletGetCoins)
        .unwrap_err();

    assert!(err.to_string().contains("not requested in manifest"));
    assert!(
        err.to_string()
            .contains(UserBridgeCapability::WalletGetCoins.key())
    );
}

#[test]
fn with_network_whitelist_entry_added_rejects_unrequested_entry() {
    let requested = requested_permissions();
    let granted = SagaGrantedPermissions::new(&requested, [], [], BTreeMap::new()).unwrap();

    let entry = network_entry("https", "evil.example.com");

    let err = granted
        .with_network_whitelist_entry_added(&requested, entry)
        .unwrap_err();

    assert!(
        err.to_string()
            .contains("granted shared network whitelist entry not requested in manifest")
    );
}

#[test]
fn with_network_whitelist_entry_for_network_added_rejects_unrequested_network() {
    let requested = requested_permissions();
    let granted = SagaGrantedPermissions::new(&requested, [], [], BTreeMap::new()).unwrap();

    let err = granted
        .with_network_whitelist_entry_for_network_added(
            &requested,
            "testnet11",
            network_entry("https", "mainnet-optional.example.com"),
        )
        .unwrap_err();

    assert!(
        err.to_string()
            .contains("granted network-specific whitelist entry for unrequested network")
    );
}

#[test]
fn with_network_whitelist_entry_for_network_added_rejects_unrequested_entry() {
    let requested = requested_permissions();
    let granted = SagaGrantedPermissions::new(&requested, [], [], BTreeMap::new()).unwrap();

    let err = granted
        .with_network_whitelist_entry_for_network_added(
            &requested,
            "mainnet",
            network_entry("https", "evil.example.com"),
        )
        .unwrap_err();

    assert!(
        err.to_string()
            .contains("granted network-specific whitelist entry not requested in manifest")
    );
}

#[test]
fn effective_whitelist_for_network_merges_shared_and_network_specific_entries() {
    let requested = requested_permissions();

    let granted = SagaGrantedPermissions::new(
        &requested,
        [],
        [network_entry("https", "required.example.com")],
        BTreeMap::from([(
            "mainnet".to_string(),
            BTreeSet::from([network_entry("https", "mainnet-required.example.com")]),
        )]),
    )
    .unwrap();

    let effective = granted
        .network()
        .effective_whitelist_for_network("mainnet")
        .into_iter()
        .collect::<BTreeSet<_>>();

    let expected = BTreeSet::from([
        network_entry("https", "required.example.com"),
        network_entry("https", "mainnet-required.example.com"),
    ]);

    assert_eq!(effective, expected);
}

#[test]
fn requested_permissions_reject_secret_capability_with_required_network() {
    let err = SagaRequestedPermissions::new(
        SagaRequestedNetworkPermissions::new(
            [network_entry("https", "required.example.com")],
            [],
            [],
        )
        .unwrap(),
        SagaRequestedCapabilities::new([UserBridgeCapability::WalletGetSecretKey], []),
    )
    .unwrap_err();

    assert!(
        err.to_string()
            .contains("cannot include both external access and sensitive secret access"),
        "unexpected error: {err}"
    );
}

#[test]
fn granted_permissions_reject_secret_capability_with_optional_network_grant() {
    let requested = SagaRequestedPermissions::new(
        SagaRequestedNetworkPermissions::new(
            [],
            [network_entry("https", "optional.example.com")],
            [],
        )
        .unwrap(),
        SagaRequestedCapabilities::new([], [UserBridgeCapability::WalletGetSecretKey]),
    )
    .unwrap();

    let err = SagaGrantedPermissions::new(
        &requested,
        [UserBridgeCapability::WalletGetSecretKey],
        [network_entry("https", "optional.example.com")],
        BTreeMap::new(),
    )
    .unwrap_err();

    assert!(
        err.to_string()
            .contains("cannot include both external access and sensitive secret access"),
        "unexpected error: {err}"
    );
}

#[test]
fn granted_permissions_reject_secret_capability_with_external_capability() {
    let requested = SagaRequestedPermissions::new(
        SagaRequestedNetworkPermissions::empty(),
        SagaRequestedCapabilities::new(
            [],
            [
                UserBridgeCapability::WalletGetSecretKey,
                UserBridgeCapability::WalletSendXch,
            ],
        ),
    )
    .unwrap();

    let err = SagaGrantedPermissions::new(
        &requested,
        [
            UserBridgeCapability::WalletGetSecretKey,
            UserBridgeCapability::WalletSendXch,
        ],
        [],
        BTreeMap::new(),
    )
    .unwrap_err();

    assert!(
        err.to_string()
            .contains("cannot include both external access and sensitive secret access"),
        "unexpected error: {err}"
    );
}

#[test]
fn external_url_opening_is_effective_without_a_user_grant() {
    let requested =
        SagaRequestedCapabilities::new([UserBridgeCapability::EnvironmentOpenExternalUrl], []);

    let effective = requested.resolve_effective_grants([]);

    assert_eq!(
        effective,
        vec![UserBridgeCapability::EnvironmentOpenExternalUrl]
    );
}

#[test]
fn external_url_opening_cannot_be_added_as_a_user_grant() {
    let requested = SagaRequestedPermissions::new(
        SagaRequestedNetworkPermissions::empty(),
        SagaRequestedCapabilities::new([UserBridgeCapability::EnvironmentOpenExternalUrl], []),
    )
    .unwrap();

    let err = SagaGrantedPermissions::new(
        &requested,
        [UserBridgeCapability::EnvironmentOpenExternalUrl],
        [],
        BTreeMap::new(),
    )
    .unwrap_err();

    assert!(
        err.to_string().contains("not user grantable"),
        "unexpected error: {err}"
    );
}

#[test]
fn requested_permissions_reject_required_secret_access_with_external_url_opening() {
    let err = SagaRequestedPermissions::new(
        SagaRequestedNetworkPermissions::empty(),
        SagaRequestedCapabilities::new(
            [
                UserBridgeCapability::WalletGetSecretKey,
                UserBridgeCapability::EnvironmentOpenExternalUrl,
            ],
            [],
        ),
    )
    .unwrap_err();

    assert!(
        err.to_string()
            .contains("cannot include both external access and sensitive secret access"),
        "unexpected error: {err}"
    );
}

#[test]
fn requested_permissions_reject_secret_access_with_handle_resolution() {
    // Handles an app resolves are sent to the XCHandles API, which could carry secrets out.
    let err = SagaRequestedPermissions::new(
        SagaRequestedNetworkPermissions::empty(),
        SagaRequestedCapabilities::new(
            [
                UserBridgeCapability::WalletGetSecretKey,
                UserBridgeCapability::WalletResolveHandle,
            ],
            [],
        ),
    )
    .unwrap_err();

    assert!(
        err.to_string()
            .contains("cannot include both external access and sensitive secret access"),
        "unexpected error: {err}"
    );
}

#[test]
fn requested_permissions_allow_secret_access_with_known_handles() {
    // Reading known handles never leaves the device.
    SagaRequestedPermissions::new(
        SagaRequestedNetworkPermissions::empty(),
        SagaRequestedCapabilities::new(
            [
                UserBridgeCapability::WalletGetSecretKey,
                UserBridgeCapability::WalletGetHandles,
            ],
            [],
        ),
    )
    .unwrap();
}
