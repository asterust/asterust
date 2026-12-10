//! `dhcp-security`
//! `vlans { <name> { forwarding-options { dhcp-security { ... } } } }`.
//!
//! DHCP snooping and the features built on it: dynamic ARP inspection, IP source guard, neighbor discovery inspection,
//! option 82 and DHCPv6 options. The original CLI configures them at `ethernet-switching-options secure-access-port`,
//! which `ethernet_switching_options` reads.
//!
//! # See also
//!
//! - [dhcp-security](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcp-security-edit-vlans.html)
//! - [arp-inspection](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/arp-inspection-port-security.html)
//! - [ip-source-guard](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ip-source-guard-port-security.html)
//! - [ipv6-source-guard](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ipv6-source-guard-port-security.html)
//! - [neighbor-discovery-inspection](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/nd-inspection-edit-vlans-port-security.html)
//! - [no-dhcp-snooping](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-dhcp-snooping-edit-vlans.html)
//! - [no-dhcpv6-snooping](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-dhcpv6-snooping-edit-vlans.html)
//! - [mine-dhcp-client-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mine-dhcp-client-options.html)
//! - [mine-dhcpv6-client-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mine-dhcpv6-client-options.html)
//! - [group (DHCP Security)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/group-edit-vlans.html)
//! - [overrides (DHCP Security)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/overrides-edit-vlans.html)
//! - [static-ip](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-ip-edit-ethernet-switching-options-port-security.html)
//! - [static-ipv6](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-ipv6-edit-vlans-dhcp-security.html)
//! - [trusted (DHCP Security)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/trusted-edit-vlans.html)
//! - [untrusted (VLAN)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/untrusted-edit-vlans.html)
//! - [no-option82](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-option-82-edit-vlans.html)
//! - [no-option16](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-option-16-edit-vlans.html)
//! - [no-option18](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-option-18-edit-vlans.html)
//! - [no-option37](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-option-37-edit-vlans.html)
//! - [no-dhcpv6-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-dhcpv6-options-edit-vlans.html)
//! - [Example: Configuring IP Source Guard and Dynamic ARP Inspection to Protect the Switch from IP Spoofing and ARP Spoofing](https://networkingdocs.hpe.com/documentation/us/en/software/junos/security-services/topics/example/port-security-protect-from-spoofing-els.html), for the first example behind the tests
//! - [Example: Configuring IPv6 Source Guard and Neighbor Discovery Inspection to Protect a Switch from IPv6 Address Spoofing](https://networkingdocs.hpe.com/documentation/us/en/software/junos/security-services/topics/example/port-security-protect-from-ipv6-spoofing-els.html), for the second

mod dhcpv6_options;
mod option_82;

pub use dhcpv6_options::{VlanDhcpv6Options, VlanDhcpv6RelayOption};
pub use option_82::{VlanOption82, VlanOption82CircuitId, VlanOption82RemoteId};

use crate::{
    active_children, arg_of, child_block, first_word, has_leaf, list_values, named_children, split_name, value_after,
};
use asterust::config::ConfigLine;
use dhcpv6_options::parse_dhcpv6_options;
use option_82::parse_option_82;

/// `static-ip` or `static-ipv6`: an IP-MAC binding added to the snooping database.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanStaticBinding {
    pub address: String,
    pub mac: Option<String>,
    /// Only on the original CLI form of `static-ip`.
    pub vlan: Option<String>,
}

/// An `interface <name>` of a DHCP security group.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanDhcpSecurityInterface {
    pub name: String,
    pub static_ips: Vec<VlanStaticBinding>,
    pub static_ipv6s: Vec<VlanStaticBinding>,
}

/// The `overrides` of a DHCP security group.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanDhcpSecurityOverrides {
    pub no_dhcpv6_options: bool,
    pub no_option16: bool,
    pub no_option18: bool,
    pub no_option37: bool,
    pub no_option82: bool,
    pub trusted: bool,
    pub untrusted: bool,
}

/// A `group <name>` of access interfaces with DHCP security attributes of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanDhcpSecurityGroup {
    pub name: String,
    pub interfaces: Vec<VlanDhcpSecurityInterface>,
    pub overrides: Option<VlanDhcpSecurityOverrides>,
}

/// The `dhcp-security` statement of a VLAN.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanDhcpSecurity {
    pub arp_inspection: bool,
    pub arp_inspection_forwarding_class: Option<String>,
    pub ip_source_guard: bool,
    pub ipv6_source_guard: bool,
    pub neighbor_discovery_inspection: bool,
    pub no_dhcp_snooping: bool,
    pub no_dhcpv6_snooping: bool,
    pub mine_dhcp_client_options: bool,
    pub mine_dhcpv6_client_options: bool,
    pub groups: Vec<VlanDhcpSecurityGroup>,
    pub option_82: Option<VlanOption82>,
    pub dhcpv6_options: Option<VlanDhcpv6Options>,
}

/// The names of `<keyword> <name>;`, `<keyword> [ <name> ... ];` and `<keyword> { <name>; ... }` in `parent`.
pub(super) fn names(parent: &ConfigLine, keyword: &str) -> Vec<String> {
    let mut names = Vec::new();
    for statement in active_children(parent).filter(|c| c.text == keyword || c.arg(keyword).is_some()) {
        if let Some(arg) = statement.arg(keyword) {
            names.extend(list_values(arg));
        }
        names.extend(
            active_children(statement)
                .filter_map(|c| first_word(&c.text))
                .map(str::to_string),
        );
    }
    names
}

/// The value of `<keyword> <value>;`, an empty string for `<keyword>;`, and `None` if there is no such statement.
pub(super) fn scope(parent: &ConfigLine, keyword: &str) -> Option<String> {
    match arg_of(parent, keyword) {
        Some(value) => Some(value.to_string()),
        None => has_leaf(parent, keyword).then(String::new),
    }
}

fn bindings(interface: &ConfigLine, keyword: &str) -> Vec<VlanStaticBinding> {
    active_children(interface)
        .filter_map(|statement| {
            let (address, rest) = split_name(statement.arg(keyword)?);
            let words: Vec<&str> = rest
                .split_whitespace()
                .chain(active_children(statement).flat_map(|c| c.text.split_whitespace()))
                .collect();
            Some(VlanStaticBinding {
                address: address.to_string(),
                mac: value_after(&words, "mac"),
                vlan: value_after(&words, "vlan"),
            })
        })
        .collect()
}

fn parse_group(name: &str, group: &ConfigLine) -> VlanDhcpSecurityGroup {
    VlanDhcpSecurityGroup {
        name: name.to_string(),
        interfaces: named_children(group, "interface")
            .map(|(name, interface)| VlanDhcpSecurityInterface {
                name: name.to_string(),
                static_ips: bindings(interface, "static-ip"),
                static_ipv6s: bindings(interface, "static-ipv6"),
            })
            .collect(),
        overrides: child_block(group, "overrides").map(|overrides| VlanDhcpSecurityOverrides {
            no_dhcpv6_options: has_leaf(overrides, "no-dhcpv6-options"),
            no_option16: has_leaf(overrides, "no-option16"),
            no_option18: has_leaf(overrides, "no-option18"),
            no_option37: has_leaf(overrides, "no-option37"),
            no_option82: has_leaf(overrides, "no-option82"),
            trusted: has_leaf(overrides, "trusted"),
            untrusted: has_leaf(overrides, "untrusted"),
        }),
    }
}

pub(super) fn parse_dhcp_security(dhcp: &ConfigLine) -> VlanDhcpSecurity {
    let arp = child_block(dhcp, "arp-inspection");
    let relay_outside = has_leaf(dhcp, "light-weight-dhcpv6-relay") || has_leaf(dhcp, "lightweight-dhcpv6-relay");
    VlanDhcpSecurity {
        arp_inspection: arp.is_some(),
        arp_inspection_forwarding_class: arp
            .and_then(|block| arg_of(block, "forwarding-class"))
            .map(str::to_string),
        ip_source_guard: has_leaf(dhcp, "ip-source-guard"),
        ipv6_source_guard: has_leaf(dhcp, "ipv6-source-guard"),
        neighbor_discovery_inspection: has_leaf(dhcp, "neighbor-discovery-inspection"),
        no_dhcp_snooping: has_leaf(dhcp, "no-dhcp-snooping"),
        no_dhcpv6_snooping: has_leaf(dhcp, "no-dhcpv6-snooping"),
        mine_dhcp_client_options: has_leaf(dhcp, "mine-dhcp-client-options"),
        mine_dhcpv6_client_options: has_leaf(dhcp, "mine-dhcpv6-client-options"),
        groups: named_children(dhcp, "group")
            .map(|(name, group)| parse_group(name, group))
            .collect(),
        option_82: child_block(dhcp, "option-82").map(parse_option_82),
        dhcpv6_options: child_block(dhcp, "dhcpv6-options")
            .map(|options| parse_dhcpv6_options(options, relay_outside))
            .or_else(|| {
                relay_outside.then(|| VlanDhcpv6Options {
                    lightweight_relay: true,
                    ..VlanDhcpv6Options::default()
                })
            }),
    }
}

#[cfg(test)]
mod tests {
    use crate::vlans::vlans;
    use asterust::config::juniper;

    fn dhcp(body: &str) -> super::VlanDhcpSecurity {
        let text = format!(
            "vlans {{\n    v {{\n        forwarding-options {{\n            dhcp-security {{\n{body}\n            }}\n        }}\n    }}\n}}\n"
        );
        vlans(&juniper::parse_braces(&text))
            .remove(0)
            .forwarding_options
            .unwrap()
            .dhcp_security
            .unwrap()
    }

    // Adapted from the Security Services Administration Guide, Example: Configuring IP Source Guard and Dynamic ARP
    // Inspection to Protect the Switch from IP Spoofing and ARP Spoofing, and Example: Configuring IPv6 Source Guard and
    // Neighbor Discovery Inspection to Protect a Switch from IPv6 Address Spoofing (the `show vlans ... forwarding-options`
    // results); see the README "Sources".
    #[test]
    fn reads_the_guide_spoofing_protection() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    employee-vlan {
        forwarding-options {
            dhcp-security {
                arp-inspection;
                ip-source-guard;
            }
        }
    }
    sales {
        forwarding-options {
            dhcp-security {
                neighbor-discovery-inspection;
                ipv6-source-guard;
            }
        }
    }
}
"#,
        ));
        let v4 = vlans[0]
            .forwarding_options
            .as_ref()
            .unwrap()
            .dhcp_security
            .as_ref()
            .unwrap();
        assert!(v4.arp_inspection && v4.ip_source_guard);
        assert!(!v4.ipv6_source_guard && !v4.neighbor_discovery_inspection && !v4.no_dhcp_snooping);
        assert!(v4.arp_inspection_forwarding_class.is_none() && v4.groups.is_empty());
        let v6 = vlans[1]
            .forwarding_options
            .as_ref()
            .unwrap()
            .dhcp_security
            .as_ref()
            .unwrap();
        assert!(v6.neighbor_discovery_inspection && v6.ipv6_source_guard);
        assert!(!v6.arp_inspection && !v6.ip_source_guard);
    }

    // Adapted from the same guide, Using Lightweight DHCPv6 Relay Agent (LDRA) (the `set` commands, written in the brace
    // form).
    #[test]
    fn reads_the_guide_ldra_options() {
        let dhcp = dhcp(
            r#"
light-weight-dhcpv6-relay;
dhcpv6-options {
    option-16;
    option-18 {
        use-interface-description logical;
    }
    option-37 {
        prefix host-name;
    }
    option-79;
}
"#,
        );
        let options = dhcp.dhcpv6_options.unwrap();
        assert!(options.option_16 && options.option_79 && options.lightweight_relay);
        assert_eq!(options.option_16_use_string, None);
        let option_18 = options.option_18.unwrap();
        assert_eq!(option_18.use_interface_description.as_deref(), Some("logical"));
        assert!(option_18.prefix.is_empty());
        assert_eq!(options.option_37.unwrap().prefix, ["host-name"]);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_simple_statements() {
        let dhcp = dhcp(
            r#"
arp-inspection {
    forwarding-class expedited-forwarding;
}
no-dhcp-snooping;
no-dhcpv6-snooping;
mine-dhcp-client-options;
mine-dhcpv6-client-options;
lightweight-dhcpv6-relay;
dhcpv6-options {
    option-16 {
        use-string vendor;
    }
}
"#,
        );
        assert!(dhcp.arp_inspection && dhcp.no_dhcp_snooping && dhcp.no_dhcpv6_snooping);
        assert_eq!(
            dhcp.arp_inspection_forwarding_class.as_deref(),
            Some("expedited-forwarding")
        );
        assert!(dhcp.mine_dhcp_client_options && dhcp.mine_dhcpv6_client_options);
        let options = dhcp.dhcpv6_options.unwrap();
        assert!(options.option_16 && options.lightweight_relay && options.option_18.is_none());
        assert_eq!(options.option_16_use_string.as_deref(), Some("vendor"));
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_groups_and_static_bindings() {
        let dhcp = dhcp(
            r#"
group servers {
    interface ge-0/0/1.0 {
        static-ip 192.0.2.10 {
            mac 00:11:22:33:44:55;
        }
        static-ip 192.0.2.11 {
            vlan v;
            mac 00:11:22:33:44:56;
        }
        static-ipv6 2001:db8::10 {
            mac 00:11:22:33:44:57;
        }
    }
    interface ge-0/0/2.0;
    overrides {
        no-dhcpv6-options;
        no-option16;
        no-option18;
        no-option37;
        no-option82;
        trusted;
    }
}
group untrusted-trunks {
    interface ge-0/0/9.0;
    overrides {
        untrusted;
    }
}
"#,
        );
        assert_eq!(dhcp.groups.len(), 2);
        let servers = &dhcp.groups[0];
        assert_eq!(servers.name, "servers");
        assert_eq!(servers.interfaces.len(), 2);
        let interface = &servers.interfaces[0];
        assert_eq!(interface.name, "ge-0/0/1.0");
        assert_eq!(interface.static_ips.len(), 2);
        assert_eq!(interface.static_ips[0].address, "192.0.2.10");
        assert_eq!(interface.static_ips[0].mac.as_deref(), Some("00:11:22:33:44:55"));
        assert_eq!(interface.static_ips[0].vlan, None);
        assert_eq!(interface.static_ips[1].vlan.as_deref(), Some("v"));
        assert_eq!(interface.static_ipv6s[0].address, "2001:db8::10");
        assert!(servers.interfaces[1].static_ips.is_empty());
        let overrides = servers.overrides.as_ref().unwrap();
        assert!(overrides.no_dhcpv6_options && overrides.no_option16 && overrides.no_option18);
        assert!(overrides.no_option37 && overrides.no_option82 && overrides.trusted && !overrides.untrusted);
        assert!(dhcp.groups[1].overrides.as_ref().unwrap().untrusted);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_option_82() {
        let dhcp = dhcp(
            r#"
option-82 {
    circuit-id {
        prefix {
            host-name;
            routing-instance-name;
        }
        use-interface-description logical;
        use-vlan-id;
    }
    remote-id {
        host-name;
        mac;
        prefix hostname;
        use-interface-description;
        use-string rid;
    }
    vendor-id {
        use-string vid;
    }
}
"#,
        );
        let option = dhcp.option_82.unwrap();
        let circuit = option.circuit_id.unwrap();
        assert_eq!(circuit.prefix, ["host-name", "routing-instance-name"]);
        assert_eq!(circuit.use_interface_description.as_deref(), Some("logical"));
        assert!(circuit.use_vlan_id);
        let remote = option.remote_id.unwrap();
        assert!(remote.host_name && remote.mac);
        assert_eq!(remote.prefix.as_deref(), Some("hostname"));
        assert_eq!(remote.use_interface_description.as_deref(), Some(""));
        assert_eq!(remote.use_string.as_deref(), Some("rid"));
        assert_eq!(option.vendor_id_use_string.as_deref(), Some("vid"));
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_dhcpv6_relay_options() {
        let dhcp = dhcp(
            r#"
dhcpv6-options {
    option-18 {
        prefix {
            host-name;
            vlan-id;
        }
        use-interface-mac;
        use-interface-index device;
        use-interface-name logical;
        use-string port;
    }
    option-37 {
        prefix [ logical-system-name vlan-name ];
        use-interface-description device;
    }
}
"#,
        );
        let options = dhcp.dhcpv6_options.unwrap();
        assert!(!options.option_16 && !options.option_79);
        let option_18 = options.option_18.unwrap();
        assert_eq!(option_18.prefix, ["host-name", "vlan-id"]);
        assert!(option_18.use_interface_mac);
        assert_eq!(option_18.use_interface_index.as_deref(), Some("device"));
        assert_eq!(option_18.use_interface_name.as_deref(), Some("logical"));
        assert_eq!(option_18.use_string.as_deref(), Some("port"));
        let option_37 = options.option_37.unwrap();
        assert_eq!(option_37.prefix, ["logical-system-name", "vlan-name"]);
        assert_eq!(option_37.use_interface_description.as_deref(), Some("device"));
        assert!(!option_37.use_interface_mac);
    }
}
