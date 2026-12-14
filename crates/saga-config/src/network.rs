use std::sync::LazyLock;

use chik_wallet_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use serde_with::{hex::Hex, serde_as};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct NetworkList {
    pub networks: Vec<Network>,
}

impl Default for NetworkList {
    fn default() -> Self {
        Self {
            // These will inherit from the mainnet and testnet11 networks anyway
            // So we don't need to include the introducers in the config
            // The idea is if we add new introducers over time, they will automatically
            // be added to the mainnet and testnet11 networks for everyone
            networks: vec![
                Network {
                    additional_dns_introducers: Vec::new(),
                    additional_peer_introducers: Vec::new(),
                    xchandles: None,
                    ..MAINNET.clone()
                },
                Network {
                    additional_dns_introducers: Vec::new(),
                    additional_peer_introducers: Vec::new(),
                    xchandles: None,
                    ..TESTNET11.clone()
                },
            ],
        }
    }
}

impl NetworkList {
    pub fn by_name(&self, name: &str) -> Option<&Network> {
        self.networks.iter().find(|network| network.name == name)
    }
}

#[serde_as]
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct Network {
    pub name: String,
    pub ticker: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(
        default = "default_precision",
        skip_serializing_if = "is_default_precision"
    )]
    pub precision: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_id: Option<String>,
    pub default_port: u16,
    #[serde_as(as = "Hex")]
    #[specta(type = String)]
    pub genesis_challenge: Bytes32,
    #[serde_as(as = "Option<Hex>")]
    #[specta(type = Option<String>)]
    pub agg_sig_me: Option<Bytes32>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        rename = "dns_introducers"
    )]
    pub additional_dns_introducers: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        rename = "peer_introducers"
    )]
    pub additional_peer_introducers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherit: Option<InheritedNetwork>,
    /// Overrides the XCHandles deployment for this network. When unset, the deployment
    /// is inherited from the built-in network named by `inherit`, if there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xchandles: Option<XchandlesConfig>,
    /// Whether to drop auto-discovered peers that stop sending new peaks. Disable this for
    /// networks that don't create blocks regularly, such as simulators, where a live peer can go
    /// quiet for a long time.
    #[serde(default = "default_drop_silent_peers", skip_serializing_if = "is_true")]
    pub drop_silent_peers: bool,
}

/// The XCHandles deployment used to resolve handles on a network.
///
/// The constants must match the ones committed to in the registry's launcher solution,
/// since they determine the registry's puzzle and therefore which slots are authentic.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct XchandlesConfig {
    #[serde_as(as = "Hex")]
    #[specta(type = String)]
    pub registry_launcher_id: Bytes32,
    #[serde_as(as = "Hex")]
    #[specta(type = String)]
    pub price_singleton_launcher_id: Bytes32,
    #[serde_as(as = "Hex")]
    #[specta(type = String)]
    pub precommit_payout_puzzle_hash: Bytes32,
    pub relative_block_height: u32,
    pub api_url: String,
}

impl Network {
    pub fn prefix(&self) -> String {
        self.prefix
            .clone()
            .unwrap_or_else(|| self.ticker.to_lowercase())
    }

    pub fn network_id(&self) -> String {
        self.network_id.clone().unwrap_or_else(|| self.name.clone())
    }

    /// The additional data signed by every `AGG_SIG_ME` condition on this network.
    ///
    /// Built-in networks use their chain's fixed value, which on Chik mainnet is deliberately
    /// distinct from the genesis challenge. A custom network falls back to its genesis
    /// challenge, so its signatures can't be replayed elsewhere.
    pub fn agg_sig_me(&self) -> Bytes32 {
        self.agg_sig_me
            .unwrap_or_else(|| match self.same_chain_as() {
                Some(InheritedNetwork::Mainnet) => MAINNET_CONSTANTS.agg_sig_me_additional_data,
                Some(InheritedNetwork::Testnet11) => TESTNET11_CONSTANTS.agg_sig_me_additional_data,
                None => self.genesis_challenge,
            })
    }

    pub fn dns_introducers(&self) -> Vec<String> {
        match self.inherit {
            Some(InheritedNetwork::Mainnet) => {
                let mut introducers = self.additional_dns_introducers.clone();
                for introducer in &MAINNET.additional_dns_introducers {
                    if !introducers.contains(introducer) {
                        introducers.push(introducer.clone());
                    }
                }
                introducers
            }
            Some(InheritedNetwork::Testnet11) => {
                let mut introducers = self.additional_dns_introducers.clone();
                for introducer in &TESTNET11.additional_dns_introducers {
                    if !introducers.contains(introducer) {
                        introducers.push(introducer.clone());
                    }
                }
                introducers
            }
            None => self.additional_dns_introducers.clone(),
        }
    }

    pub fn peer_introducers(&self) -> Vec<String> {
        match self.inherit {
            Some(InheritedNetwork::Mainnet) => {
                let mut introducers = self.additional_peer_introducers.clone();
                for introducer in &MAINNET.additional_peer_introducers {
                    if !introducers.contains(introducer) {
                        introducers.push(introducer.clone());
                    }
                }
                introducers
            }
            Some(InheritedNetwork::Testnet11) => {
                let mut introducers = self.additional_peer_introducers.clone();
                for introducer in &TESTNET11.additional_peer_introducers {
                    if !introducers.contains(introducer) {
                        introducers.push(introducer.clone());
                    }
                }
                introducers
            }
            None => self.additional_peer_introducers.clone(),
        }
    }

    /// The XCHandles deployment for this network, or `None` if XCHandles isn't supported.
    ///
    /// A network only inherits a built-in deployment if it shares that network's genesis
    /// challenge, so a custom network never silently resolves handles against mainnet.
    pub fn xchandles(&self) -> Option<XchandlesConfig> {
        if let Some(xchandles) = &self.xchandles {
            return Some(xchandles.clone());
        }

        let inherited = match self.same_chain_as()? {
            InheritedNetwork::Mainnet => &*MAINNET,
            InheritedNetwork::Testnet11 => &*TESTNET11,
        };

        inherited.xchandles.clone()
    }

    /// The built-in network this one inherits from, if it's the same chain, so services for
    /// that network (such as XCHandles and Coinset) work for this one too. A custom network that
    /// only borrows a built-in network's introducers isn't the same chain.
    pub fn same_chain_as(&self) -> Option<InheritedNetwork> {
        let inherit = self.inherit?;

        let inherited = match inherit {
            InheritedNetwork::Mainnet => &*MAINNET,
            InheritedNetwork::Testnet11 => &*TESTNET11,
        };

        (inherited.genesis_challenge == self.genesis_challenge).then_some(inherit)
    }
}

fn default_drop_silent_peers() -> bool {
    true
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_true(value: &bool) -> bool {
    *value
}

fn default_precision() -> u8 {
    12
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_default_precision(precision: &u8) -> bool {
    *precision == 12
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
pub enum InheritedNetwork {
    #[serde(rename = "mainnet")]
    Mainnet,
    #[serde(rename = "testnet11")]
    Testnet11,
}

pub static MAINNET: LazyLock<Network> = LazyLock::new(|| Network {
    name: "mainnet".to_string(),
    network_id: None,
    default_port: 9678,
    ticker: "XCK".to_string(),
    prefix: None,
    precision: 12,
    genesis_challenge: MAINNET_CONSTANTS.genesis_challenge,
    agg_sig_me: None,
    // Taken from chik-blockchain's `util/initial-config.yaml`. The DNS entry publishes peer
    // addresses as its A records, which is what the discovery loop expects, and the introducer
    // answers the introducer request on the network port.
    additional_dns_introducers: vec!["dns-introducer.chiknetwork.com".to_string()],
    additional_peer_introducers: vec!["introducer.chiknetwork.com".to_string()],
    inherit: Some(InheritedNetwork::Mainnet),
    // XCHandles is a deployment on the Chia chain, so it doesn't exist on Chik.
    xchandles: None,
    drop_silent_peers: true,
});

pub static TESTNET11: LazyLock<Network> = LazyLock::new(|| Network {
    name: "testnet11".to_string(),
    network_id: None,
    default_port: 59678,
    ticker: "TXCK".to_string(),
    prefix: None,
    precision: 12,
    genesis_challenge: TESTNET11_CONSTANTS.genesis_challenge,
    agg_sig_me: None,
    // The DNS introducer serves every network this chain runs; the legacy introducer is
    // mainnet-only, so testnet relies on the DNS entry alone.
    additional_dns_introducers: vec!["dns-introducer.chiknetwork.com".to_string()],
    additional_peer_introducers: Vec::new(),
    inherit: Some(InheritedNetwork::Testnet11),
    // XCHandles is a deployment on the Chia chain, so it doesn't exist on Chik.
    xchandles: None,
    drop_silent_peers: true,
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mainnet_matches_the_chik_chain() {
        use hex_literal::hex;

        assert_eq!(
            MAINNET.genesis_challenge,
            Bytes32::new(hex!(
                "4b8f8f2f852c0a89a0f97a1bc91f1806e1f2efd4924fc3a82bec9a7b31b61f31"
            ))
        );
        assert_eq!(
            MAINNET.agg_sig_me(),
            Bytes32::new(hex!(
                "6952ce05c863008c10b211baab87ee58e11c52fda1b9a13d0190d48d6b18354b"
            ))
        );
        assert_eq!(MAINNET.ticker, "XCK");
        assert_eq!(MAINNET.prefix(), "xck");
        assert_eq!(MAINNET.default_port, 9678);

        // The naming service is deployed on the Chia chain, not this one.
        assert!(MAINNET.xchandles().is_none());
        // Peers come from the hosts published in chik-blockchain's initial-config.yaml.
        assert_eq!(
            MAINNET.dns_introducers(),
            vec!["dns-introducer.chiknetwork.com".to_string()]
        );
        assert_eq!(
            MAINNET.peer_introducers(),
            vec!["introducer.chiknetwork.com".to_string()]
        );
    }

    #[test]
    fn test_same_chain_as() {
        assert!(matches!(
            MAINNET.same_chain_as(),
            Some(InheritedNetwork::Mainnet)
        ));
        assert!(matches!(
            TESTNET11.same_chain_as(),
            Some(InheritedNetwork::Testnet11)
        ));

        // A custom network that inherits mainnet's introducers isn't mainnet.
        let custom = Network {
            genesis_challenge: Bytes32::new([1; 32]),
            ..MAINNET.clone()
        };
        assert!(custom.same_chain_as().is_none());

        let standalone = Network {
            inherit: None,
            ..MAINNET.clone()
        };
        assert!(standalone.same_chain_as().is_none());
    }

    #[test]
    fn test_default_networks_inherit_xchandles() {
        let list = NetworkList::default();

        for (name, expected) in [("mainnet", &*MAINNET), ("testnet11", &*TESTNET11)] {
            let network = list.by_name(name).unwrap();
            assert!(network.xchandles.is_none());
            assert_eq!(network.xchandles(), expected.xchandles);
        }
    }

    #[test]
    fn test_custom_network_has_no_xchandles() {
        let network = Network {
            name: "simulator0".to_string(),
            genesis_challenge: Bytes32::new([7; 32]),
            inherit: None,
            xchandles: None,
            ..TESTNET11.clone()
        };

        assert_eq!(network.xchandles(), None);
    }

    #[test]
    fn test_inherit_requires_matching_genesis_challenge() {
        let network = Network {
            name: "fork".to_string(),
            genesis_challenge: Bytes32::new([7; 32]),
            inherit: Some(InheritedNetwork::Mainnet),
            xchandles: None,
            ..MAINNET.clone()
        };

        assert_eq!(network.xchandles(), None);
    }

    #[test]
    fn test_xchandles_override() {
        let custom = XchandlesConfig {
            registry_launcher_id: Bytes32::new([1; 32]),
            price_singleton_launcher_id: Bytes32::new([2; 32]),
            precommit_payout_puzzle_hash: Bytes32::new([3; 32]),
            relative_block_height: 4,
            api_url: "http://localhost:8080".to_string(),
        };

        let network = Network {
            name: "simulator0".to_string(),
            inherit: None,
            xchandles: Some(custom.clone()),
            ..TESTNET11.clone()
        };

        let toml = toml::to_string_pretty(&network).unwrap();
        let parsed: Network = toml::from_str(&toml).unwrap();
        assert_eq!(parsed.xchandles(), Some(custom));
    }

    #[test]
    fn test_drop_silent_peers_defaults_to_enabled() {
        let toml = toml::to_string_pretty(&*TESTNET11).unwrap();
        assert!(!toml.contains("drop_silent_peers"));

        let parsed: Network = toml::from_str(&toml).unwrap();
        assert!(parsed.drop_silent_peers);

        let network = Network {
            name: "simulator0".to_string(),
            drop_silent_peers: false,
            ..TESTNET11.clone()
        };

        let toml = toml::to_string_pretty(&network).unwrap();
        let parsed: Network = toml::from_str(&toml).unwrap();
        assert!(!parsed.drop_silent_peers);
    }
}
