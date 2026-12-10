//! `vlan`
//! `secure-access-port { vlan (all | <name>) { ... } }`.
//!
//! # See also
//!
//! - [vlan (Access Port Security)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-port-security.html)
//! - [arp-inspection](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/arp-inspection-port-security.html)
//! - [forwarding-class](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/forwarding-class-edit-ethernet-switching-options.html)
//! - [dhcp-option82](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcp-option82-edit-ethernet-switching-options-port-security.html)
//! - [circuit-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/circuit-id-edit-ethernet-switching-options-port-security.html)
//! - [prefix (circuit ID)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/prefix-edit-ethernet-switching-options-circuit-id-port-security.html)
//! - [remote-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/remote-id-edit-ethernet-switching-options-port-security.html)
//! - [prefix (remote ID)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/prefix-edit-ethernet-switching-options-remote-id-port-security.html)
//! - [use-interface-description](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/use-interface-description-edit-ethernet-switching-options-port-security.html)
//! - [use-vlan-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/use-vlan-id-edit-ethernet-switching-options-port-security.html)
//! - [use-string](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/use-string-edit-ethernet-switching-options-port-security.html)
//! - [vendor-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vendor-id-edit-ethernet-switching-options-port-security.html)
//! - [examine-dhcp](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/examine-dhcp-port-security.html)
//! - [examine-dhcpv6](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/examine-dhcpv6-port-security.html)
//! - [examine-fip](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/examine-fip-edit-ethernet-switching-options.html)
//! - [examine-vn2vn](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/examine-vn2vn-edit-ethernet-switching-options.html)
//! - [beacon-period](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/beacon-period-edit-ethernet-switching-options.html)
//! - [fc-map](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/fc-map-edit-ethernet-switching-options.html)
//! - [ip-source-guard](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ip-source-guard-port-security.html)
//! - [ipv6-source-guard](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ipv6-source-guard-port-security.html)
//! - [mac-move-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-move-limit-port-security.html)
//! - [neighbor-discovery-inspection](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/nd-inspection-edit-vlans-port-security.html)
//! - [no-option-37](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-option-37-edit-vlans.html)

use super::{limit, SecureAccessLimit};
use crate::{arg_of, child_block, has_leaf, named_children, split_name, toggle};
use asterust::config::ConfigLine;

/// The `circuit-id` of `dhcp-option82`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureCircuitId {
    /// e.g. `hostname`.
    pub prefix: Option<String>,
    pub use_interface_description: bool,
    pub use_vlan_id: bool,
}

/// The `remote-id` of `dhcp-option82`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureRemoteId {
    /// `hostname`, `mac` or `none`.
    pub prefix: Option<String>,
    pub use_interface_description: bool,
    pub use_string: Option<String>,
}

/// The `dhcp-option82` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureOption82 {
    pub circuit_id: Option<SecureCircuitId>,
    pub remote_id: Option<SecureRemoteId>,
    /// `vendor-id` is configured, with or without a string.
    pub vendor_id: bool,
    pub vendor_id_string: Option<String>,
}

/// The `examine-fip` statement: FIP snooping of an FCoE VLAN.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureExamineFip {
    /// The FCoE mapped address prefix.
    pub fc_map: Option<String>,
    /// `examine-vn2vn`: VN_Port to VN_Port FIP snooping.
    pub examine_vn2vn: bool,
    /// Milliseconds, from `examine-vn2vn { beacon-period ...; }`.
    pub beacon_period: Option<String>,
}

/// A `vlan` of `secure-access-port`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureAccessVlan {
    /// The VLAN name or `all`.
    pub name: String,
    /// `Some(true)` for `arp-inspection`, `Some(false)` for `no-arp-inspection`.
    pub arp_inspection: Option<bool>,
    pub arp_inspection_forwarding_class: Option<String>,
    pub dhcp_option82: Option<SecureOption82>,
    pub examine_dhcp: Option<bool>,
    pub examine_dhcp_forwarding_class: Option<String>,
    pub examine_dhcpv6: Option<bool>,
    pub examine_dhcpv6_forwarding_class: Option<String>,
    pub examine_fip: Option<SecureExamineFip>,
    pub ip_source_guard: Option<bool>,
    pub ipv6_source_guard: Option<bool>,
    pub mac_move_limit: Option<SecureAccessLimit>,
    pub neighbor_discovery_inspection: Option<bool>,
    /// `no-option-37` (written `no-option37` in the syntax block).
    pub no_option_37: bool,
}

/// The `forwarding-class` of `<name>` or `no-<name>`, written as a block.
fn forwarding_class(vlan: &ConfigLine, name: &str) -> Option<String> {
    child_block(vlan, name)
        .or_else(|| child_block(vlan, &format!("no-{name}")))
        .and_then(|block| arg_of(block, "forwarding-class"))
        .map(str::to_string)
}

fn parse_option_82(option: &ConfigLine) -> SecureOption82 {
    let vendor = crate::active_children(option).find(|c| c.text == "vendor-id" || c.arg("vendor-id").is_some());
    SecureOption82 {
        circuit_id: child_block(option, "circuit-id").map(|id| SecureCircuitId {
            prefix: arg_of(id, "prefix").map(str::to_string),
            use_interface_description: has_leaf(id, "use-interface-description"),
            use_vlan_id: has_leaf(id, "use-vlan-id"),
        }),
        remote_id: child_block(option, "remote-id").map(|id| SecureRemoteId {
            prefix: arg_of(id, "prefix").map(str::to_string),
            use_interface_description: has_leaf(id, "use-interface-description"),
            use_string: arg_of(id, "use-string").map(str::to_string),
        }),
        vendor_id: vendor.is_some(),
        vendor_id_string: vendor
            .and_then(|line| line.arg("vendor-id"))
            .map(|s| s.trim_matches('"').to_string()),
    }
}

fn parse_examine_fip(fip: &ConfigLine) -> SecureExamineFip {
    let vn2vn = child_block(fip, "examine-vn2vn");
    SecureExamineFip {
        fc_map: arg_of(fip, "fc-map").map(str::to_string),
        examine_vn2vn: vn2vn.is_some(),
        beacon_period: vn2vn
            .and_then(|block| arg_of(block, "beacon-period"))
            .map(str::to_string),
    }
}

pub(super) fn parse_vlans(secure: &ConfigLine) -> Vec<SecureAccessVlan> {
    named_children(secure, "vlan")
        .map(|(name, vlan)| SecureAccessVlan {
            name: split_name(name).0.to_string(),
            arp_inspection: toggle(vlan, "arp-inspection"),
            arp_inspection_forwarding_class: forwarding_class(vlan, "arp-inspection"),
            dhcp_option82: child_block(vlan, "dhcp-option82").map(parse_option_82),
            examine_dhcp: toggle(vlan, "examine-dhcp"),
            examine_dhcp_forwarding_class: forwarding_class(vlan, "examine-dhcp"),
            examine_dhcpv6: toggle(vlan, "examine-dhcpv6"),
            examine_dhcpv6_forwarding_class: forwarding_class(vlan, "examine-dhcpv6"),
            examine_fip: child_block(vlan, "examine-fip").map(parse_examine_fip),
            ip_source_guard: toggle(vlan, "ip-source-guard"),
            ipv6_source_guard: toggle(vlan, "ipv6-source-guard"),
            mac_move_limit: limit(vlan, "mac-move-limit"),
            neighbor_discovery_inspection: toggle(vlan, "neighbor-discovery-inspection"),
            no_option_37: has_leaf(vlan, "no-option-37") || has_leaf(vlan, "no-option37"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_vlan_statements() {
        let secure = ethernet_switching_options(&juniper::parse_braces(
            r#"
ethernet-switching-options {
    secure-access-port {
        vlan all {
            arp-inspection {
                forwarding-class dai;
            }
            examine-dhcp {
                forwarding-class snoop;
            }
            no-examine-dhcpv6;
            ip-source-guard;
            no-ipv6-source-guard;
            mac-move-limit 3 action log;
            neighbor-discovery-inspection;
            no-option-37;
        }
        vlan employee {
            dhcp-option82 {
                circuit-id {
                    prefix hostname;
                    use-vlan-id;
                }
                remote-id {
                    prefix mac;
                    use-string rack-4;
                }
                vendor-id "Juniper-Switch";
            }
            no-arp-inspection;
            examine-fip {
                examine-vn2vn {
                    beacon-period 90000;
                }
                fc-map 0x0EFC04;
            }
        }
        vlan bare {
            dhcp-option82 {
                circuit-id {
                    use-interface-description;
                }
                remote-id {
                    use-interface-description;
                }
                vendor-id;
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .secure_access_port
        .unwrap();
        assert_eq!(secure.vlans.len(), 3);
        let all = &secure.vlans[0];
        assert_eq!((all.name.as_str(), all.arp_inspection), ("all", Some(true)));
        assert_eq!(all.arp_inspection_forwarding_class.as_deref(), Some("dai"));
        assert_eq!(
            (all.examine_dhcp, all.examine_dhcp_forwarding_class.as_deref()),
            (Some(true), Some("snoop"))
        );
        assert_eq!(
            (all.examine_dhcpv6, all.ip_source_guard, all.ipv6_source_guard),
            (Some(false), Some(true), Some(false))
        );
        let limit = all.mac_move_limit.as_ref().unwrap();
        assert_eq!(
            (limit.limit.as_deref(), limit.action.as_deref()),
            (Some("3"), Some("log"))
        );
        assert_eq!(all.neighbor_discovery_inspection, Some(true));
        assert!(all.no_option_37 && all.dhcp_option82.is_none() && all.examine_fip.is_none());
        let employee = &secure.vlans[1];
        assert_eq!(employee.arp_inspection, Some(false));
        let option = employee.dhcp_option82.as_ref().unwrap();
        let circuit = option.circuit_id.as_ref().unwrap();
        assert_eq!(circuit.prefix.as_deref(), Some("hostname"));
        assert!(circuit.use_vlan_id && !circuit.use_interface_description);
        let remote = option.remote_id.as_ref().unwrap();
        assert_eq!(
            (remote.prefix.as_deref(), remote.use_string.as_deref()),
            (Some("mac"), Some("rack-4"))
        );
        assert!(option.vendor_id);
        assert_eq!(option.vendor_id_string.as_deref(), Some("Juniper-Switch"));
        let fip = employee.examine_fip.as_ref().unwrap();
        assert!(fip.examine_vn2vn);
        assert_eq!(
            (fip.beacon_period.as_deref(), fip.fc_map.as_deref()),
            (Some("90000"), Some("0x0EFC04"))
        );
        let bare = secure.vlans[2].dhcp_option82.as_ref().unwrap();
        assert!(bare.circuit_id.as_ref().unwrap().use_interface_description);
        assert!(bare.remote_id.as_ref().unwrap().use_interface_description);
        assert!(bare.vendor_id && bare.vendor_id_string.is_none());
    }
}
