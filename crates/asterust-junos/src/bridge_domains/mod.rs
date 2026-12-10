//! `bridge-domains`
//! `bridge-domains { <name> { ... } }`, also inside a routing instance.
//!
//! The Layer 2 bridge domains of MX Series and ACX Series routers: the domain type, the VLAN IDs, the member
//! interfaces, the routing interface, the private VLANs, the `bridge-options` of MAC learning and the multicast
//! snooping options. The `igmp-snooping`, `dhcp-relay`, `dhcp-security`, `evpn-vnid`, `ovsdb-managed`,
//! `enable-mac-move-action` and `irb-enhanced-scale` statements are not extracted so far.
//!
//! # See also
//!
//! - [bridge-domains](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bridge-domains-edit.html)
//! - [`[edit bridge-domains]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-bridge-domains.html)
//! - [domain-type](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/domain-type-edit-bridge-domains.html)
//! - [interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-edit-bridge-domains.html)
//! - [routing-interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/routing-interface-edit-bridge-domains.html)
//! - [vlan-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-id-edit-vlans-qfx-series.html)
//! - [vlan-id-list](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-id-list-edit-bridge-domains.html)
//! - [vlan-tags](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-tags-edit-bridge-domains.html)
//! - [no-irb-layer-2-copy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-irb-layer-2-copy-edit-bridge-domains.html)
//! - [no-local-switching](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-local-switching-edit-bridge-domains.html)
//! - [no-arp-suppression](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-arp-suppression-edit-bridge-domains.html)
//! - [service-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/service-id-edit-bridge-domains.html)
//! - [isolated-vlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/isolated-vlan-edit-bridge-domains-mx-series.html)
//! - [community-vlans](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/community-vlan-edit-bridge-domains-mx-series.html)
//! - [bridge-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bridge-domains-edit-bridge-options.html)
//! - [Example: Configuring Multicast Snooping](https://networkingdocs.hpe.com/documentation/us/en/software/junos/multicast/topics/topic-map/mcast-snooping.html), for the examples behind the test

use crate::interfaces::{parse_vlan_tags, VlanTags};
use crate::multicast_snooping_options::{parse_multicast_snooping_options, MulticastSnoopingOptions};
use crate::switch_options::{parse_switch_options, SwitchOptions};
use crate::{active_children, arg_of, args_of, child_block, has_leaf, list_values, split_name, top_level};
use asterust::config::{Config, ConfigLine};

/// A `bridge-domains <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BridgeDomain {
    pub name: String,
    /// `bridge`.
    pub domain_type: Option<String>,
    /// The member interfaces, e.g. `ge-0/0/1.0`.
    pub interfaces: Vec<String>,
    /// A number, `all` or `none`.
    pub vlan_id: Option<String>,
    /// The `vlan-id-list`, e.g. `["100", "200-300"]`.
    pub vlan_id_list: Vec<String>,
    pub vlan_tags: Option<VlanTags>,
    /// The `irb.<n>` interface that routes the domain.
    pub routing_interface: Option<String>,
    pub no_irb_layer_2_copy: bool,
    pub no_local_switching: bool,
    pub no_arp_suppression: bool,
    pub service_id: Option<String>,
    /// The isolated VLAN ID of a private VLAN.
    pub isolated_vlan: Option<String>,
    /// The community VLAN IDs of a private VLAN.
    pub community_vlans: Vec<String>,
    /// The `bridge-options`, which have the shape of `switch-options`.
    pub bridge_options: Option<SwitchOptions>,
    pub multicast_snooping_options: Option<MulticastSnoopingOptions>,
}

fn parse_bridge_domain(name: &str, domain: &ConfigLine) -> BridgeDomain {
    let field = |keyword: &str| arg_of(domain, keyword).map(str::to_string);
    BridgeDomain {
        name: name.to_string(),
        domain_type: field("domain-type"),
        interfaces: args_of(domain, "interface")
            .into_iter()
            .flat_map(list_values)
            .map(|interface| split_name(&interface).0.to_string())
            .collect(),
        vlan_id: field("vlan-id"),
        vlan_id_list: args_of(domain, "vlan-id-list")
            .into_iter()
            .flat_map(list_values)
            .collect(),
        vlan_tags: parse_vlan_tags(domain),
        routing_interface: field("routing-interface"),
        no_irb_layer_2_copy: has_leaf(domain, "no-irb-layer-2-copy"),
        no_local_switching: has_leaf(domain, "no-local-switching"),
        no_arp_suppression: has_leaf(domain, "no-arp-suppression"),
        service_id: field("service-id"),
        isolated_vlan: field("isolated-vlan"),
        community_vlans: args_of(domain, "community-vlans")
            .into_iter()
            .flat_map(list_values)
            .collect(),
        bridge_options: child_block(domain, "bridge-options").map(parse_switch_options),
        multicast_snooping_options: child_block(domain, "multicast-snooping-options")
            .map(parse_multicast_snooping_options),
    }
}

/// The bridge domains of a `bridge-domains` block, which is also where a routing instance keeps its own.
pub(crate) fn parse_bridge_domains(block: &ConfigLine) -> Vec<BridgeDomain> {
    // Bridge domain names have no spaces; this skips `apply-groups` and similar statements.
    active_children(block)
        .filter(|child| !child.text.contains(' '))
        .map(|domain| parse_bridge_domain(&domain.text, domain))
        .collect()
}

/// Returns every bridge domain under the top-level `bridge-domains` block.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::bridge_domains::bridge_domains;
///
/// let config = juniper::parse_braces("bridge-domains {\n    bd1 {\n        domain-type bridge;\n        vlan-id 100;\n    }\n}\n");
/// let domains = bridge_domains(&config);
/// assert_eq!(domains[0].name, "bd1");
/// assert_eq!(domains[0].vlan_id.as_deref(), Some("100"));
/// ```
pub fn bridge_domains(config: &Config) -> Vec<BridgeDomain> {
    top_level(config, "bridge-domains")
        .map(parse_bridge_domains)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routing_instances::routing_instances;
    use asterust::config::juniper;

    // Adapted from the Multicast Protocols User Guide, Example: Configuring Multicast Snooping: the `show
    // bridge-domains` and `show routing-instances` results; see the README "Sources".
    #[test]
    fn reads_the_guide_bridge_domains() {
        let domains = bridge_domains(&juniper::parse_braces(
            r#"
bridge-domains {
    domain1 {
        multicast-snooping-options {
            forwarding-cache {
                threshold {
                    suppress 100;
                    reuse 50;
                }
            }
        }
    }
}
"#,
        ));
        assert_eq!(domains.len(), 1);
        assert_eq!(domains[0].name, "domain1");
        let cache = domains[0]
            .multicast_snooping_options
            .as_ref()
            .unwrap()
            .forwarding_cache
            .as_ref()
            .unwrap();
        assert_eq!(
            (cache.suppress.as_deref(), cache.reuse.as_deref()),
            (Some("100"), Some("50"))
        );
        assert!(domains[0].domain_type.is_none() && domains[0].interfaces.is_empty());

        let instances = routing_instances(&juniper::parse_braces(
            r#"
routing-instances {
    ce1 {
        instance-type virtual-switch;
        bridge-domains {
            domain1 {
                domain-type bridge;
                vlan-id 100;
                interface ge-0/3/9.0;
                interface ge-0/0/6.0;
                multicast-snooping-options {
                    flood-groups 224.0.0.5;
                    ignore-stp-topology-change;
                }
            }
        }
    }
}
"#,
        ));
        let domain = &instances[0].bridge_domains[0];
        assert_eq!(domain.name, "domain1");
        assert_eq!(domain.domain_type.as_deref(), Some("bridge"));
        assert_eq!(domain.vlan_id.as_deref(), Some("100"));
        assert_eq!(domain.interfaces, ["ge-0/3/9.0", "ge-0/0/6.0"]);
        let snooping = domain.multicast_snooping_options.as_ref().unwrap();
        assert_eq!(snooping.flood_groups, ["224.0.0.5"]);
        assert!(snooping.ignore_stp_topology_change);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_other_statements() {
        let domains = bridge_domains(&juniper::parse_braces(
            r#"
bridge-domains {
    bd-vlans {
        domain-type bridge;
        vlan-id-list [ 100 200-300 ];
        routing-interface irb.100;
        no-irb-layer-2-copy;
        no-local-switching;
        no-arp-suppression;
        service-id 7;
        isolated-vlan 11;
        community-vlans [ 12 13 ];
        interface [ ge-0/0/1.0 ge-0/0/2.0 ];
        bridge-options {
            mac-table-size 500 {
                packet-action drop;
            }
            interface ge-0/0/1.0 {
                interface-mac-limit 10;
                mac-pinning;
                static-mac 00:11:22:33:44:55;
            }
            no-mac-learning;
        }
    }
    bd-tags {
        vlan-tags outer 100 inner 200;
    }
    bd-all {
        vlan-id all;
    }
}
"#,
        ));
        assert_eq!(domains.len(), 3);
        let vlans = &domains[0];
        assert_eq!(vlans.vlan_id_list, ["100", "200-300"]);
        assert_eq!(vlans.routing_interface.as_deref(), Some("irb.100"));
        assert!(vlans.no_irb_layer_2_copy && vlans.no_local_switching && vlans.no_arp_suppression);
        assert_eq!(vlans.service_id.as_deref(), Some("7"));
        assert_eq!(vlans.isolated_vlan.as_deref(), Some("11"));
        assert_eq!(vlans.community_vlans, ["12", "13"]);
        assert_eq!(vlans.interfaces, ["ge-0/0/1.0", "ge-0/0/2.0"]);
        let options = vlans.bridge_options.as_ref().unwrap();
        assert_eq!(options.mac_table_size.as_ref().unwrap().limit.as_deref(), Some("500"));
        assert!(options.no_mac_learning);
        assert!(options.interfaces[0].mac_pinning);
        assert_eq!(options.interfaces[0].static_macs[0].address, "00:11:22:33:44:55");
        assert!(domains[1].vlan_tags.is_some());
        assert_eq!(domains[2].vlan_id.as_deref(), Some("all"));
        assert!(domains[2].bridge_options.is_none() && domains[2].multicast_snooping_options.is_none());
    }
}
