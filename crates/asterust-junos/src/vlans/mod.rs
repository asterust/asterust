//! `vlans`
//! `vlans { <name> { ... } }`.
//!
//! The VLANs of a switch: ID, members, Layer 3 interface, private VLAN settings and the filters and MAC aging of the
//! VLAN. The `switch-options` and `dot1q-tunneling` sub-hierarchies are read, the others are not extracted so
//! far, and `forwarding-options` only has `dhcp-security`, `fip-security`, `filter` and `flood`.
//!
//! # See also
//!
//! - [`[edit vlans]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-vlans.html)
//! - [description (VLAN)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/description-edit-vlans-qfx-series.html)
//! - [vlan-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-id-edit-vlans-qfx-series.html)
//! - [vlan-id-list](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-id-list-edit-bridge-domains.html)
//! - [vlan-range](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-range-edit-vlans-bridging.html)
//! - [vlan-tags](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-tags-edit-bridge-domains.html)
//! - [vlan-prune](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-prune-edit-vlans.html)
//! - [l3-interface (VLAN)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/l3-interface-edit-vlans-qfx-series.html)
//! - [l3-interface-ingress-counting](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/l3-interface-ingress-counting-edit-vlans.html)
//! - [no-local-switching (VLAN)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-local-switching-edit-vlans-private-vlans-ex-series.html)
//! - [primary-vlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/primary-vlan-edit-vlans-private-vlans-qfx-series.html)
//! - [isolation-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/isolation-id-edit-vlans-ex-series.html)
//! - [mac-table-aging-time](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-table-aging-time-bridging.html)
//! - [mac-limit (VLAN)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-limit-edit-vlans-qfx-series.html)
//! - [flood (VLANs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/flood-edit-vlans.html)
//! - [filter (VLANs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/filter-bridging-ex-series.html)
//! - [service-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/service-id-edit-switch-options-and-edit-vlans.html)
//! - [no-arp-suppression](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-arp-suppression-edit-bridge-domains.html)
//! - [switch-options (VLANs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bridge-domains-edit-bridge-options.html)
//! - [dot1q-tunneling](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dot1q-tunneling-edit-ethernet-switching-options-qinq-ex-series.html)
//! - [Example: Configuring PVLANs with Secondary VLAN Trunk Ports and Promiscuous Access Ports on a QFX Series Switch](https://networkingdocs.hpe.com/documentation/us/en/software/junos/multicast-l2/topics/example/private-secondary-vlans-qfx-series.html), for the example behind the test

mod dhcp_security;
mod dot1q_tunneling;
mod forwarding_options;
mod interface;
mod pvlan;
mod vxlan;

pub use dhcp_security::{
    VlanDhcpSecurity, VlanDhcpSecurityGroup, VlanDhcpSecurityInterface, VlanDhcpSecurityOverrides, VlanDhcpv6Options,
    VlanDhcpv6RelayOption, VlanOption82, VlanOption82CircuitId, VlanOption82RemoteId, VlanStaticBinding,
};
pub use dot1q_tunneling::{VlanDot1qTunneling, VlanLayer2ProtocolTunneling};
pub use forwarding_options::{VlanFipInterface, VlanFipSecurity, VlanForwardingOptions};
pub use interface::VlanInterface;
pub use pvlan::{VlanPrivateVlan, VlanPvlan};
pub use vxlan::VlanVxlan;

use crate::interfaces::{parse_vlan_tags, VlanTags};
use crate::switch_options::{parse_switch_options, SwitchOptions};
use crate::{
    active_children, arg_of, args_of, child_block, has_leaf, list_values, split_name, statement_words, top_level,
    value_after,
};
use asterust::config::{Config, ConfigLine};
use dot1q_tunneling::parse_dot1q_tunneling;
use forwarding_options::{filter_of, flood_input_of, parse_forwarding_options};
use interface::collect_interfaces;
use pvlan::{parse_private_vlan, parse_pvlan};
use vxlan::parse_vxlan;

/// A `vlans <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Vlan {
    pub name: String,
    pub description: Option<String>,
    /// A number, `all` or `none`.
    pub vlan_id: Option<String>,
    /// The `vlan-id-list`, e.g. `["100", "200-300"]`.
    pub vlan_id_list: Vec<String>,
    /// e.g. `"100 - 199"`, which creates one VLAN per ID.
    pub vlan_range: Option<String>,
    pub vlan_tags: Option<VlanTags>,
    /// The `interface` members; those of a private VLAN carry their role.
    pub interfaces: Vec<VlanInterface>,
    /// The `l3-interface` (`irb.<n>` or `vlan.<n>`) of the VLAN.
    pub l3_interface: Option<String>,
    pub l3_interface_ingress_counting: Option<String>,
    pub no_local_switching: bool,
    /// The primary VLAN of a secondary (community or isolated) VLAN.
    pub primary_vlan: Option<String>,
    /// The VLAN is a private VLAN.
    pub pvlan: Option<VlanPvlan>,
    /// The VLAN is a secondary VLAN (EX Series syntax).
    pub private_vlan: Option<VlanPrivateVlan>,
    /// The interswitch isolated VLAN, written `isolation-id <id>` on the VLAN or inside `vlan-id <id> { ... }`.
    pub isolation_id: Option<String>,
    pub vlan_prune: bool,
    /// Seconds, or `unlimited`.
    pub mac_table_aging_time: Option<String>,
    /// The maximum number of MAC addresses of the VLAN, from `mac-limit <limit>`.
    pub mac_limit: Option<String>,
    /// `log`, from `mac-limit <limit> action log`.
    pub mac_limit_action: Option<String>,
    /// The filter of `flood { input <filter>; }`.
    pub flood_input: Option<String>,
    /// The filter of `filter input <filter>;`.
    pub filter_input: Option<String>,
    /// The filter of `filter output <filter>;`.
    pub filter_output: Option<String>,
    pub service_id: Option<String>,
    pub no_arp_suppression: bool,
    pub forwarding_options: Option<VlanForwardingOptions>,
    pub vxlan: Option<VlanVxlan>,
    /// The MAC learning and VXLAN settings of the VLAN.
    pub switch_options: Option<SwitchOptions>,
    /// Q-in-Q tunneling; `Some` also for a bare `dot1q-tunneling;`.
    pub dot1q_tunneling: Option<VlanDot1qTunneling>,
}

/// Reads one VLAN from the block called `name`; also used for the VLANs of a routing instance.
pub(crate) fn parse_vlan(name: &str, vlan: &ConfigLine) -> Vlan {
    let field = |keyword: &str| arg_of(vlan, keyword).map(str::to_string);
    let vlan_id_block = active_children(vlan).find(|c| c.arg("vlan-id").is_some());
    let mut interfaces = Vec::new();
    collect_interfaces(vlan, &mut interfaces);
    if let Some(block) = vlan_id_block {
        collect_interfaces(block, &mut interfaces);
    }
    let mac_limit_words = statement_words(vlan, "mac-limit");
    Vlan {
        name: name.to_string(),
        description: field("description"),
        vlan_id: field("vlan-id").map(|id| split_name(&id).0.to_string()),
        vlan_id_list: args_of(vlan, "vlan-id-list")
            .into_iter()
            .flat_map(list_values)
            .collect(),
        vlan_range: field("vlan-range"),
        vlan_tags: parse_vlan_tags(vlan),
        interfaces,
        l3_interface: field("l3-interface").map(|arg| split_name(&arg).0.to_string()),
        l3_interface_ingress_counting: field("l3-interface-ingress-counting"),
        no_local_switching: has_leaf(vlan, "no-local-switching"),
        primary_vlan: field("primary-vlan"),
        pvlan: parse_pvlan(vlan),
        private_vlan: parse_private_vlan(vlan),
        isolation_id: field("isolation-id").or_else(|| {
            vlan_id_block
                .and_then(|block| arg_of(block, "isolation-id"))
                .map(str::to_string)
        }),
        vlan_prune: has_leaf(vlan, "vlan-prune"),
        mac_table_aging_time: field("mac-table-aging-time"),
        mac_limit: mac_limit_words
            .as_ref()
            .and_then(|words| words.first())
            .map(|w| w.to_string()),
        mac_limit_action: mac_limit_words.as_ref().and_then(|words| value_after(words, "action")),
        flood_input: flood_input_of(vlan),
        filter_input: filter_of(vlan, "input"),
        filter_output: filter_of(vlan, "output"),
        forwarding_options: child_block(vlan, "forwarding-options").map(parse_forwarding_options),
        vxlan: child_block(vlan, "vxlan").map(parse_vxlan),
        switch_options: child_block(vlan, "switch-options").map(parse_switch_options),
        dot1q_tunneling: child_block(vlan, "dot1q-tunneling").map(parse_dot1q_tunneling),
        service_id: field("service-id"),
        no_arp_suppression: has_leaf(vlan, "no-arp-suppression"),
    }
}

/// Returns every VLAN under the top-level `vlans` block.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::vlans::vlans;
///
/// let config = juniper::parse_braces("vlans {\n    v100 {\n        vlan-id 100;\n    }\n}\n");
/// let vlans = vlans(&config);
/// assert_eq!(vlans[0].name, "v100");
/// assert_eq!(vlans[0].vlan_id.as_deref(), Some("100"));
/// ```
pub fn vlans(config: &Config) -> Vec<Vlan> {
    let Some(root) = top_level(config, "vlans") else {
        return Vec::new();
    };
    parse_vlans(root)
}

/// The VLANs of a `vlans` block, which is also where a routing instance keeps its own.
pub(crate) fn parse_vlans(block: &ConfigLine) -> Vec<Vlan> {
    // VLAN names have no spaces; this skips `apply-groups` and similar statements.
    active_children(block)
        .filter(|c| !c.text.contains(' '))
        .map(|vlan| parse_vlan(&vlan.text, vlan))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    // Adapted from the Ethernet Switching User Guide, Example: Configuring PVLANs with Secondary VLAN Trunk Ports and
    // Promiscuous Access Ports on a QFX Series Switch (the `vlans` block of the Switch 1 results, shortened); see the
    // README "Sources".
    #[test]
    fn reads_the_guide_private_vlans() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    comm300 {
        vlan-id 300;
        interface {
            xe-0/0/3.0;
        }
        primary-vlan pvlan100;
    }
    pvlan100 {
        vlan-id 100;
        interface {
            xe-0/0/0.0;
            xe-0/0/2.0;
            xe-0/0/3.0;
            xe-0/0/1.0 {
                pvlan-trunk;
            }
        }
        no-local-switching;
        isolation-id 200;
    }
    pvlan400 {
        vlan-id 400;
        interface {
            xe-0/0/5.0;
            xe-0/0/1.0 {
                pvlan-trunk;
            }
        }
        no-local-switching;
        isolation-id 500;
    }
}
"#,
        ));
        assert_eq!(vlans.len(), 3);
        let community = &vlans[0];
        assert_eq!(community.name, "comm300");
        assert_eq!(community.vlan_id.as_deref(), Some("300"));
        assert_eq!(community.primary_vlan.as_deref(), Some("pvlan100"));
        assert_eq!(community.interfaces.len(), 1);
        assert_eq!(community.interfaces[0].name, "xe-0/0/3.0");
        assert!(!community.interfaces[0].pvlan_trunk && !community.no_local_switching);
        let primary = &vlans[1];
        assert_eq!(primary.vlan_id.as_deref(), Some("100"));
        assert_eq!(primary.isolation_id.as_deref(), Some("200"));
        assert!(primary.no_local_switching);
        let names: Vec<_> = primary.interfaces.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["xe-0/0/0.0", "xe-0/0/2.0", "xe-0/0/3.0", "xe-0/0/1.0"]);
        assert!(primary.interfaces[3].pvlan_trunk);
        assert!(!primary.interfaces[0].pvlan_trunk);
        assert_eq!(vlans[2].isolation_id.as_deref(), Some("500"));
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_set_forms_of_private_vlans() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    pvlan100 {
        vlan-id 100;
        pvlan {
            isolation-vlan-id 200;
            extend-secondary-vlan-id 300;
        }
        interface xe-0/0/0.0 {
            isolated;
        }
        interface xe-0/0/1.0 promiscuous;
        interfaces xe-0/0/2.0 {
            isolated;
            promiscuous;
        }
    }
    plain {
        pvlan;
    }
    secondary {
        private-vlan community vlan-id 600;
    }
}
"#,
        ));
        let primary = &vlans[0];
        let pvlan = primary.pvlan.as_ref().unwrap();
        assert_eq!(pvlan.isolation_vlan_id.as_deref(), Some("200"));
        assert_eq!(pvlan.extend_secondary_vlan_id.as_deref(), Some("300"));
        assert!(primary.interfaces[0].isolated && !primary.interfaces[0].promiscuous);
        assert!(primary.interfaces[1].promiscuous && !primary.interfaces[1].isolated);
        assert!(primary.interfaces[2].isolated && primary.interfaces[2].promiscuous);
        assert_eq!(vlans[1].pvlan, Some(VlanPvlan::default()));
        let secondary = vlans[2].private_vlan.as_ref().unwrap();
        assert_eq!(secondary.kind, "community");
        assert_eq!(secondary.vlan_id.as_deref(), Some("600"));
        assert!(vlans[2].pvlan.is_none() && vlans[2].interfaces.is_empty());
    }

    // Adapted from the Ethernet Switching User Guide, Example: Configure Layer 2 Protocol Tunneling on EX Series
    // Switches Without ELS Support (the `show vlans customer-1 dot1q-tunneling` results inside a `vlans` block); see the
    // README "Sources".
    #[test]
    fn reads_the_guide_layer2_protocol_tunneling() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    customer-1 {
        dot1q-tunneling {
            layer2-protocol-tunneling {
                stp {
                    drop-threshold 50;
                    shutdown-threshold 100;
                }
            }
        }
    }
}
"#,
        ));
        let tunneling = vlans[0].dot1q_tunneling.as_ref().unwrap();
        assert!(tunneling.customer_vlans.is_empty());
        assert_eq!(tunneling.layer2_protocol_tunneling.len(), 1);
        let stp = &tunneling.layer2_protocol_tunneling[0];
        assert_eq!(stp.protocol, "stp");
        assert_eq!(stp.drop_threshold.as_deref(), Some("50"));
        assert_eq!(stp.shutdown_threshold.as_deref(), Some("100"));
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_dot1q_tunneling_forms() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    bare {
        dot1q-tunneling;
    }
    customers {
        dot1q-tunneling {
            customer-vlans [ 10 20-30 native ];
            layer2-protocol-tunneling all;
            layer2-protocol-tunneling lldp drop-threshold 20;
            layer2-protocol-tunneling {
                lacp;
                cdp {
                    shutdown-threshold 80;
                }
            }
        }
    }
    none {
        vlan-id 5;
    }
}
"#,
        ));
        assert_eq!(vlans[0].dot1q_tunneling, Some(VlanDot1qTunneling::default()));
        let tunneling = vlans[1].dot1q_tunneling.as_ref().unwrap();
        assert_eq!(tunneling.customer_vlans, ["10", "20-30", "native"]);
        let protocols: Vec<_> = tunneling
            .layer2_protocol_tunneling
            .iter()
            .map(|p| {
                (
                    p.protocol.as_str(),
                    p.drop_threshold.as_deref(),
                    p.shutdown_threshold.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            protocols,
            [
                ("all", None, None),
                ("lldp", Some("20"), None),
                ("lacp", None, None),
                ("cdp", None, Some("80")),
            ]
        );
        assert!(vlans[2].dot1q_tunneling.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_mac_limit() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    plain {
        mac-limit 500;
    }
    logged {
        mac-limit 1000 action log;
    }
    block {
        mac-limit 20 {
            action log;
        }
    }
    none {
        vlan-id 5;
    }
}
"#,
        ));
        assert_eq!(vlans[0].mac_limit.as_deref(), Some("500"));
        assert_eq!(vlans[0].mac_limit_action, None);
        assert_eq!(vlans[1].mac_limit.as_deref(), Some("1000"));
        assert_eq!(vlans[1].mac_limit_action.as_deref(), Some("log"));
        assert_eq!(vlans[2].mac_limit.as_deref(), Some("20"));
        assert_eq!(vlans[2].mac_limit_action.as_deref(), Some("log"));
        assert!(vlans[3].mac_limit.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_switch_options_of_a_vlan() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    v10 {
        vlan-id 10;
        switch-options {
            mac-table-size 500 {
                packet-action drop;
            }
            mac-move-limit 5 packet-action shutdown;
            no-mac-ip-snooping;
            interface ge-0/0/1.0 {
                no-mac-learning;
            }
        }
    }
    v20 {
        vlan-id 20;
    }
}
"#,
        ));
        let options = vlans[0].switch_options.as_ref().unwrap();
        assert_eq!(options.mac_table_size.as_ref().unwrap().limit.as_deref(), Some("500"));
        assert_eq!(
            options.mac_move_limit.as_ref().unwrap().packet_action.as_deref(),
            Some("shutdown")
        );
        assert!(options.no_mac_ip_snooping);
        assert!(options.interfaces[0].no_mac_learning);
        assert!(vlans[1].switch_options.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_other_statements() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    v10 {
        description "Users";
        vlan-id 10;
        l3-interface irb.10;
        l3-interface-ingress-counting irb.10;
        mac-table-aging-time 600;
        vlan-prune;
        no-arp-suppression;
        service-id 7;
        flood {
            input flood-filter;
        }
        filter input in-filter;
        filter output out-filter;
        interface ge-0/0/1.0;
        vlan-tags outer 100 inner 200;
    }
    bundle {
        vlan-id-list [ 100 200-300 ];
        vlan-range 400 - 499;
    }
    ex {
        vlan-id 50 {
            isolation-id 60;
            interface ge-0/0/9.0 {
                pvlan-trunk;
                ingress;
            }
        }
        mac-table-aging-time unlimited;
    }
    all {
        vlan-id all;
    }
}
"#,
        ));
        let v10 = &vlans[0];
        assert_eq!(v10.description.as_deref(), Some("Users"));
        assert_eq!(v10.l3_interface.as_deref(), Some("irb.10"));
        assert_eq!(v10.l3_interface_ingress_counting.as_deref(), Some("irb.10"));
        assert_eq!(v10.mac_table_aging_time.as_deref(), Some("600"));
        assert!(v10.vlan_prune && v10.no_arp_suppression);
        assert_eq!(v10.service_id.as_deref(), Some("7"));
        assert_eq!(v10.flood_input.as_deref(), Some("flood-filter"));
        assert_eq!(v10.filter_input.as_deref(), Some("in-filter"));
        assert_eq!(v10.filter_output.as_deref(), Some("out-filter"));
        assert_eq!(v10.interfaces[0].name, "ge-0/0/1.0");
        let tags = v10.vlan_tags.as_ref().unwrap();
        assert_eq!(
            (tags.outer.as_deref(), tags.inner.as_deref()),
            (Some("100"), Some("200"))
        );
        let bundle = &vlans[1];
        assert_eq!(bundle.vlan_id, None);
        assert_eq!(bundle.vlan_id_list, ["100", "200-300"]);
        assert_eq!(bundle.vlan_range.as_deref(), Some("400 - 499"));
        let ex = &vlans[2];
        assert_eq!(ex.vlan_id.as_deref(), Some("50"));
        assert_eq!(ex.isolation_id.as_deref(), Some("60"));
        assert!(ex.interfaces[0].pvlan_trunk && ex.interfaces[0].ingress);
        assert_eq!(ex.mac_table_aging_time.as_deref(), Some("unlimited"));
        assert_eq!(vlans[3].vlan_id.as_deref(), Some("all"));
    }

    #[test]
    fn no_vlans_is_empty() {
        assert!(vlans(&juniper::parse_braces("system {\n    host-name r1;\n}\n")).is_empty());
    }
}
