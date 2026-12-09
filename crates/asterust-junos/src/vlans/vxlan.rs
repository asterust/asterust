//! `vxlan`
//! `vlans { <name> { vxlan { ... } } }`.
//!
//! The VXLAN settings of a VLAN: the VNI, replication and the static list of remote VTEPs.
//!
//! # See also
//!
//! - [vxlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vxlan.html)
//! - [vni](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vni-vxlan.html)
//! - [translation-vni](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/translation-vni-edit-routing-instances-vlans-vxlan.html)
//! - [multicast-group](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mcast-group-vxlan.html)
//! - [ingress-node-replication](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ingress-node-replication-edit-bridge-domains-edit-vlans.html)
//! - [encapsulate-inner-vlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/encapsulate-inner-vlan.html)
//! - [decapsulate-inner-vlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/decapsulate-inner-vlan.html)
//! - [decapsulate-accept-inner-vlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/decapsulate-accept-inner-vlan.html)
//! - [ovsdb-managed](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ovsdb-managed-edit-bridge-domains-edit-vlans.html)
//! - [riot-loopback](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/riot-loopback-vlans-vxlan.html)
//! - [unreachable-vtep-aging-timer](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/unreachable-vtep-timer.html)
//! - [static-remote-vtep-list](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-remote-vtep-list-edit-vlans-bridge-domains-vxlan.html)

use crate::{arg_of, args_of, has_leaf, list_values};
use asterust::config::ConfigLine;

/// The `vxlan` statement of a VLAN.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanVxlan {
    /// The VXLAN network identifier, 0 through 16777214.
    pub vni: Option<String>,
    /// The VNI the switch translates a forwarded VNI to (seamless EVPN-VXLAN stitching).
    pub translation_vni: Option<String>,
    pub multicast_group: Option<String>,
    /// Replicate broadcast, unknown unicast and multicast traffic to each remote VTEP.
    pub ingress_node_replication: bool,
    pub encapsulate_inner_vlan: bool,
    pub decapsulate_inner_vlan: bool,
    pub decapsulate_accept_inner_vlan: bool,
    pub ovsdb_managed: bool,
    pub riot_loopback: bool,
    /// cRPD only.
    pub mtu: Option<String>,
    pub unreachable_vtep_aging_timer: Option<String>,
    /// The loopback addresses of the remote VTEPs of a static VXLAN.
    pub static_remote_vtep_list: Vec<String>,
}

pub(super) fn parse_vxlan(vxlan: &ConfigLine) -> VlanVxlan {
    let field = |keyword: &str| arg_of(vxlan, keyword).map(str::to_string);
    VlanVxlan {
        vni: field("vni"),
        translation_vni: field("translation-vni"),
        multicast_group: field("multicast-group"),
        ingress_node_replication: has_leaf(vxlan, "ingress-node-replication"),
        encapsulate_inner_vlan: has_leaf(vxlan, "encapsulate-inner-vlan"),
        decapsulate_inner_vlan: has_leaf(vxlan, "decapsulate-inner-vlan"),
        decapsulate_accept_inner_vlan: has_leaf(vxlan, "decapsulate-accept-inner-vlan"),
        ovsdb_managed: has_leaf(vxlan, "ovsdb-managed"),
        riot_loopback: has_leaf(vxlan, "riot-loopback"),
        mtu: field("mtu"),
        unreachable_vtep_aging_timer: field("unreachable-vtep-aging-timer"),
        static_remote_vtep_list: args_of(vxlan, "static-remote-vtep-list")
            .into_iter()
            .flat_map(list_values)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::vlans::vlans;
    use asterust::config::juniper;

    // Adapted from the CLI Reference page of static-remote-vtep-list, Sample Configuration 2 From QFX5XXX Switch (the
    // `vlans` block); see the README "Sources".
    #[test]
    fn reads_the_cli_reference_static_vxlan_sample() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    VLAN-1 {
        vlan-id 10001;
        interface xe-0/0/0:0.1001;
        vxlan {
            vni 10001;
            ingress-node-replication;
            static-remote-vtep-list [ 10.1.1.1 10.1.1.2 ];
        }
    }
    VLAN-2 {
        vlan-id 10002;
        interface xe-0/0/0:0.1002;
        vxlan {
            vni 10002;
            ingress-node-replication;
            static-remote-vtep-list [ 10.1.1.1 ];
        }
    }
    VLAN-3 {
        vlan-id 10003;
        interface xe-0/0/0:0.1003;
        vxlan {
            vni 10003;
            ingress-node-replication;
        }
    }
}
"#,
        ));
        assert_eq!(vlans.len(), 3);
        let first = vlans[0].vxlan.as_ref().unwrap();
        assert_eq!(first.vni.as_deref(), Some("10001"));
        assert!(first.ingress_node_replication);
        assert_eq!(first.static_remote_vtep_list, ["10.1.1.1", "10.1.1.2"]);
        let second = vlans[1].vxlan.as_ref().unwrap();
        assert_eq!(second.static_remote_vtep_list, ["10.1.1.1"]);
        let third = vlans[2].vxlan.as_ref().unwrap();
        assert!(third.static_remote_vtep_list.is_empty());
        assert_eq!(vlans[2].interfaces[0].name, "xe-0/0/0:0.1003");
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_every_vxlan_statement() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    full {
        vxlan {
            vni 100;
            translation-vni 200;
            multicast-group 233.252.0.1;
            encapsulate-inner-vlan;
            decapsulate-inner-vlan;
            decapsulate-accept-inner-vlan;
            ovsdb-managed;
            riot-loopback;
            mtu 1500;
            unreachable-vtep-aging-timer 600;
            static-remote-vtep-list 10.0.0.9;
        }
    }
    bare {
        vxlan;
    }
    plain {
        vlan-id 5;
    }
}
"#,
        ));
        let full = vlans[0].vxlan.as_ref().unwrap();
        assert_eq!(full.vni.as_deref(), Some("100"));
        assert_eq!(full.translation_vni.as_deref(), Some("200"));
        assert_eq!(full.multicast_group.as_deref(), Some("233.252.0.1"));
        assert!(full.encapsulate_inner_vlan && full.decapsulate_inner_vlan && full.decapsulate_accept_inner_vlan);
        assert!(full.ovsdb_managed && full.riot_loopback && !full.ingress_node_replication);
        assert_eq!(full.mtu.as_deref(), Some("1500"));
        assert_eq!(full.unreachable_vtep_aging_timer.as_deref(), Some("600"));
        assert_eq!(full.static_remote_vtep_list, ["10.0.0.9"]);
        assert_eq!(vlans[1].vxlan, Some(Default::default()));
        assert!(vlans[2].vxlan.is_none());
    }
}
