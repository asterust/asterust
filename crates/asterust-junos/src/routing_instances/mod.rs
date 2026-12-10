//! `routing-instances`
//! `routing-instances { ... }`.
//!
//! # See also
//!
//! - [`[edit routing-instances]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-routing-instances.html)
//! - [instance-type](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/instance-type-edit-routing-instances-vp.html)
//! - [route-distinguisher](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/route-distinguisher-edit-routing-instances-vp.html)
//! - [vrf-target](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vrf-target-edit-routing-instances-vp.html)
//! - [vrf-import](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vrf-import-edit-routing-instances-vp.html)
//! - [vrf-export](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vrf-export-edit-routing-instances-vp.html)

use crate::bridge_domains::{parse_bridge_domains, BridgeDomain};
use crate::multicast_snooping_options::{parse_multicast_snooping_options, MulticastSnoopingOptions};
use crate::protocols::bgp::{parse_srv6, BgpSrv6};
use crate::protocols::l2vpn::{parse_l2vpn, L2vpn};
use crate::protocols::lldp::{parse_lldp, Lldp};
use crate::protocols::pim::{parse_pim, Pim};
use crate::switch_options::{parse_switch_options, SwitchOptions};
use crate::vlans::{parse_vlans, Vlan};
use crate::{active_children, arg_of, args_of, child_block, list_values, top_level};
use asterust::config::{Config, ConfigLine};

/// A routing instance. Of the protocol configuration nested inside the instance only `bgp_srv6`, `l2vpn` and `lldp`
/// are extracted.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RoutingInstance {
    pub name: String,
    /// e.g. `"vrf"`, `"virtual-router"`.
    pub instance_type: Option<String>,
    pub description: Option<String>,
    pub route_distinguisher: Option<String>,
    pub interfaces: Vec<String>,
    /// From `vrf-target <target>` (both directions) or `vrf-target { import ...; }`.
    pub vrf_target_import: Option<String>,
    pub vrf_target_export: Option<String>,
    /// Policies from `vrf-import` / `vrf-export`.
    pub vrf_import_policies: Vec<String>,
    pub vrf_export_policies: Vec<String>,
    /// `protocols bgp source-packet-routing srv6`, the SRv6 service SIDs of the VRF.
    pub bgp_srv6: Option<BgpSrv6>,
    /// `protocols l2vpn`, the Layer 2 VPN of an `instance-type l2vpn` instance.
    pub l2vpn: Option<L2vpn>,
    /// `protocols lldp` of the instance.
    pub lldp: Option<Lldp>,
    /// `protocols pim` of the instance, including its `mdt` and `mvpn`.
    pub pim: Option<Pim>,
    /// The `vlans` of an instance of type `virtual-switch`.
    pub vlans: Vec<Vlan>,
    /// The `bridge-domains` of an instance of type `virtual-switch` or `vpls`.
    pub bridge_domains: Vec<BridgeDomain>,
    /// The `switch-options` of an instance of type `virtual-switch` or `evpn`.
    pub switch_options: Option<SwitchOptions>,
    pub multicast_snooping_options: Option<MulticastSnoopingOptions>,
}

impl RoutingInstance {
    /// Whether this is a VRF (`instance-type vrf`).
    pub fn is_vrf(&self) -> bool {
        self.instance_type.as_deref() == Some("vrf")
    }
}

/// Returns every instance under the top-level `routing-instances` block.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::routing_instances::routing_instances;
///
/// let config = juniper::parse_braces("routing-instances {\n    CUSTOMER-A {\n        instance-type vrf;\n    }\n}\n");
/// let instances = routing_instances(&config);
/// assert_eq!(instances[0].name, "CUSTOMER-A");
/// assert!(instances[0].is_vrf());
/// ```
pub fn routing_instances(config: &Config) -> Vec<RoutingInstance> {
    let Some(root) = top_level(config, "routing-instances") else {
        return Vec::new();
    };
    // Instance names have no spaces; this skips `apply-groups` and similar statements.
    active_children(root)
        .filter(|c| !c.text.contains(' '))
        .map(parse_instance)
        .collect()
}

fn parse_instance(line: &ConfigLine) -> RoutingInstance {
    let target_both = arg_of(line, "vrf-target");
    let target_block = child_block(line, "vrf-target");
    let target = |direction: &str| -> Option<String> {
        target_both
            .or_else(|| target_block.and_then(|b| arg_of(b, direction)))
            .map(str::to_string)
    };
    let policies =
        |keyword: &str| -> Vec<String> { args_of(line, keyword).into_iter().flat_map(list_values).collect() };

    RoutingInstance {
        name: line.text.clone(),
        instance_type: arg_of(line, "instance-type").map(str::to_string),
        description: arg_of(line, "description").map(str::to_string),
        route_distinguisher: arg_of(line, "route-distinguisher").map(str::to_string),
        interfaces: args_of(line, "interface").into_iter().map(str::to_string).collect(),
        vrf_target_import: target("import"),
        vrf_target_export: target("export"),
        vrf_import_policies: policies("vrf-import"),
        vrf_export_policies: policies("vrf-export"),
        bgp_srv6: child_block(line, "protocols")
            .and_then(|protocols| child_block(protocols, "bgp"))
            .and_then(parse_srv6),
        l2vpn: child_block(line, "protocols").and_then(parse_l2vpn),
        lldp: child_block(line, "protocols")
            .and_then(|protocols| child_block(protocols, "lldp"))
            .map(parse_lldp),
        pim: child_block(line, "protocols")
            .and_then(|protocols| child_block(protocols, "pim"))
            .map(parse_pim),
        bridge_domains: child_block(line, "bridge-domains")
            .map(parse_bridge_domains)
            .unwrap_or_default(),
        vlans: child_block(line, "vlans").map(parse_vlans).unwrap_or_default(),
        switch_options: child_block(line, "switch-options").map(parse_switch_options),
        multicast_snooping_options: child_block(line, "multicast-snooping-options")
            .map(parse_multicast_snooping_options),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    // Written from JunOS hierarchy knowledge, not adapted from documentation; see the README "Sources".
    const CONFIG: &str = r#"
routing-instances {
    CUSTOMER-A {
        instance-type vrf;
        interface ge-0/0/1.100;
        route-distinguisher 65000:1;
        vrf-target target:65000:1;
    }
    CUSTOMER-B {
        description "Customer B";
        instance-type vrf;
        interface ge-0/0/2.0;
        interface ge-0/0/3.0;
        route-distinguisher 65000:2;
        vrf-import CUSTB-IN;
        vrf-export [ CUSTB-OUT TAG-ROUTES ];
    }
    CUSTOMER-C {
        instance-type vrf;
        route-distinguisher 65000:3;
        vrf-target {
            import target:65000:3;
            export target:65000:33;
        }
    }
    MGMT {
        instance-type virtual-router;
    }
}
"#;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_vlans_of_a_virtual_switch() {
        let instances = routing_instances(&juniper::parse_braces(
            r#"
routing-instances {
    vs1 {
        instance-type virtual-switch;
        vlans {
            v100 {
                vlan-id 100;
                interface ge-0/0/1.0;
                vxlan {
                    vni 5100;
                    ingress-node-replication;
                    static-remote-vtep-list [ 10.1.1.1 10.1.1.2 ];
                }
            }
            v200 {
                vlan-id 200;
                vxlan {
                    vni 5200;
                    translation-vni 6200;
                }
            }
        }
    }
    plain {
        instance-type virtual-router;
    }
}
"#,
        ));
        let vlans = &instances[0].vlans;
        assert_eq!(vlans.len(), 2);
        assert_eq!(vlans[0].name, "v100");
        assert_eq!(vlans[0].vlan_id.as_deref(), Some("100"));
        assert_eq!(vlans[0].interfaces[0].name, "ge-0/0/1.0");
        let vxlan = vlans[0].vxlan.as_ref().unwrap();
        assert_eq!(vxlan.vni.as_deref(), Some("5100"));
        assert!(vxlan.ingress_node_replication);
        assert_eq!(vxlan.static_remote_vtep_list, ["10.1.1.1", "10.1.1.2"]);
        assert_eq!(
            vlans[1].vxlan.as_ref().unwrap().translation_vni.as_deref(),
            Some("6200")
        );
        assert!(instances[1].vlans.is_empty());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_lldp_inside_an_instance() {
        let instances = routing_instances(&juniper::parse_braces(
            r#"
routing-instances {
    MGMT {
        instance-type virtual-router;
        protocols {
            lldp {
                advertisement-interval 20;
                interface [ ge-0/0/4 ge-0/0/5 ];
                traceoptions {
                    flag all;
                }
            }
        }
    }
    PLAIN {
        instance-type virtual-router;
    }
}
"#,
        ));
        let lldp = instances[0].lldp.as_ref().unwrap();
        assert_eq!(lldp.advertisement_interval.as_deref(), Some("20"));
        assert_eq!(lldp.interfaces.len(), 2);
        assert_eq!(lldp.interfaces[1].name, "ge-0/0/5");
        assert_eq!(lldp.traceoptions.as_ref().unwrap().flags[0].name, "all");
        assert!(instances[1].lldp.is_none());
    }

    #[test]
    fn vrf_target_in_both_directions() {
        let instances = routing_instances(&juniper::parse_braces(CONFIG));
        assert_eq!(instances.len(), 4);

        let a = &instances[0];
        assert_eq!(a.name, "CUSTOMER-A");
        assert!(a.is_vrf());
        assert_eq!(a.route_distinguisher.as_deref(), Some("65000:1"));
        assert_eq!(a.interfaces, ["ge-0/0/1.100"]);
        assert_eq!(a.vrf_target_import.as_deref(), Some("target:65000:1"));
        assert_eq!(a.vrf_target_export.as_deref(), Some("target:65000:1"));
    }

    #[test]
    fn policies_target_block_and_non_vrf_instance() {
        let instances = routing_instances(&juniper::parse_braces(CONFIG));

        let b = &instances[1];
        assert_eq!(b.description.as_deref(), Some("Customer B"));
        assert_eq!(b.interfaces, ["ge-0/0/2.0", "ge-0/0/3.0"]);
        assert_eq!(b.vrf_import_policies, ["CUSTB-IN"]);
        assert_eq!(b.vrf_export_policies, ["CUSTB-OUT", "TAG-ROUTES"]);
        assert_eq!(b.vrf_target_import, None);

        let c = &instances[2];
        assert_eq!(c.vrf_target_import.as_deref(), Some("target:65000:3"));
        assert_eq!(c.vrf_target_export.as_deref(), Some("target:65000:33"));

        assert!(!instances[3].is_vrf());
    }
}
