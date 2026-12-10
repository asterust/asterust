//! `switch-options`
//! `switch-options { ... }`, also inside a routing instance and, as `vlans { <name> { switch-options { ... } } }`, in a VLAN.
//!
//! The VXLAN tunnel source, the static remote VTEPs, the route distinguisher and targets of a virtual switch, and the
//! MAC table limits, MAC notification, the redundant trunk groups, the unknown unicast forwarding and VoIP. The
//! `authentication-whitelist`, `interface-shutdown-action` and `network-isolation-profile` statements are not
//! extracted so far.
//!
//! # See also
//!
//! - [`[edit switch-options]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-switch-options.html)
//! - [switch-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/switch-options-edit.html)
//! - [vtep-source-interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vtep-source-interface.html)
//! - [remote-vtep-list](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/remote-vtep-list-routing-instances.html)
//! - [route-distinguisher](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/route-distinguisher-edit-routing-instances-vp.html)
//! - [vrf-target](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vrf-target-edit-routing-instances-vp.html)
//! - [vrf-import](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vrf-import-edit-routing-instances-vp.html)
//! - [vrf-export](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vrf-export-edit-routing-instances-vp.html)
//! - [service-id (Switch Options)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/service-id-edit-switch-options-and-edit-vlans.html)
//! - [fabric-esi](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/fabric-esi-edit-routing-instances-switch-options.html)
//! - [mac-statistics](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-statistics-edit-bridge-domains-edit-switch-options.html)
//! - [no-mac-learning](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-mac-learning-edit-bridge-domains-edit-switch-options.html)
//! - [mac-table-size](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-table-size-edit-bridge-domains-edit-switch-options.html)
//! - [interface-mac-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-mac-limit-edit-bridge-domains-edit-switch-options.html)
//! - [switch-options (VLANs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bridge-domains-edit-bridge-options.html)
//! - [mac-ip-table-size](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-ip-table-size-edit-routing-instances.html)
//! - [interface-mac-ip-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-mac-ip-limit-edit-routing-instances.html)
//! - [mac-notification](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-notification-edit-ethernet-switching-options-bridging.html)
//! - [notification-interval](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/notification-interval-edit-ethernet-switching-options-bridging.html)
//! - [mac-move-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-move-limit-port-security.html)
//! - [no-mac-aging](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-mac-aging-edit-vlans-switch-options.html)
//! - [no-mac-ip-snooping](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-mac-ip-snooping-edit-vlans-switch-options.html)
//! - [packet-action](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/packet-action-edit-bridge-domains-edit-protocols-l2-learning-edit-switch-options.html)
//! - [static-remote-vtep-list](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-remote-vtep-list-edit-vlans-bridge-domains-vxlan.html), for the sample behind the test

mod interface;
mod redundant_trunk_group;
mod unknown_unicast_forwarding;
mod voip;

pub use interface::{SwitchOptionsInterface, SwitchOptionsStaticMac, SwitchOptionsStaticMacIp};
pub use redundant_trunk_group::{RedundantTrunkGroup, RedundantTrunkLink};
pub use unknown_unicast_forwarding::UnknownUnicastForwarding;
pub use voip::VoipInterface;

use crate::{
    active_children, arg_of, args_of, child_block, has_leaf, list_values, named_children, split_name, statement_words,
    top_level, value_after,
};
use asterust::config::{Config, ConfigLine};
use interface::parse_interfaces;
pub(crate) use redundant_trunk_group::parse_redundant_trunk_groups;
pub(crate) use unknown_unicast_forwarding::parse_unknown_unicast_forwarding;
pub(crate) use voip::parse_voip;

/// A limit with the action when it is exceeded: `mac-table-size <limit> { packet-action drop; }`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsMacLimit {
    pub limit: Option<String>,
    /// `drop`.
    pub packet_action: Option<String>,
}

/// An `action-priority` of `mac-move-limit`: the lowest value is the interface acted on first.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsActionPriority {
    pub interface: String,
    pub priority: String,
}

/// The `mac-move-limit` of a VLAN: the moves of one MAC address per second.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsMacMoveLimit {
    pub limit: Option<String>,
    /// e.g. `drop`, `drop-and-log`, `log`, `none`, `shutdown` or `vlan-member-shutdown`.
    pub packet_action: Option<String>,
    pub action_priorities: Vec<SwitchOptionsActionPriority>,
}

/// The `fabric-esi <esi>` statement.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsFabricEsi {
    pub esi: String,
    pub no_install_host_route: bool,
}

/// The `switch-options` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptions {
    /// The loopback interface of the VXLAN tunnel source, e.g. `lo0.0`.
    pub vtep_source_interface: Option<String>,
    /// `inet { colored-tunnel-address <address>; }` of `vtep-source-interface`.
    pub vtep_colored_tunnel_address_inet: Option<String>,
    pub vtep_colored_tunnel_address_inet6: Option<String>,
    /// The loopback addresses of the remote VTEPs of a static VXLAN.
    pub remote_vtep_list: Vec<String>,
    pub route_distinguisher: Option<String>,
    /// From `vrf-target <target>` (both directions) or `vrf-target { import ...; }`.
    pub vrf_target_import: Option<String>,
    pub vrf_target_export: Option<String>,
    /// `vrf-target auto` or `vrf-target { auto; }`.
    pub vrf_target_auto: bool,
    pub vrf_import_policies: Vec<String>,
    pub vrf_export_policies: Vec<String>,
    pub service_id: Option<String>,
    pub fabric_esi: Option<SwitchOptionsFabricEsi>,
    pub mac_statistics: bool,
    pub no_mac_learning: bool,
    pub mac_table_size: Option<SwitchOptionsMacLimit>,
    pub interface_mac_limit: Option<SwitchOptionsMacLimit>,
    pub interfaces: Vec<SwitchOptionsInterface>,
    /// The maximum number of MAC-IP bindings.
    pub mac_ip_table_size: Option<String>,
    /// The maximum number of MAC-IP bindings per interface.
    pub interface_mac_ip_limit: Option<String>,
    pub mac_move_limit: Option<SwitchOptionsMacMoveLimit>,
    pub no_mac_aging: bool,
    pub no_mac_ip_snooping: bool,
    pub redundant_trunk_groups: Vec<RedundantTrunkGroup>,
    pub unknown_unicast_forwarding: Vec<UnknownUnicastForwarding>,
    pub voip: Vec<VoipInterface>,
    /// `mac-notification` is configured, even without an interval.
    pub mac_notification: bool,
    /// Seconds; 30 when `mac-notification` has no interval.
    pub mac_notification_interval: Option<String>,
}

/// `<keyword> <limit>;`, optionally with a block holding `packet-action <action>;`.
pub(crate) fn mac_limit(parent: &ConfigLine, keyword: &str) -> Option<SwitchOptionsMacLimit> {
    let words = statement_words(parent, keyword)?;
    Some(SwitchOptionsMacLimit {
        limit: words.first().filter(|w| **w != "packet-action").map(|w| w.to_string()),
        packet_action: value_after(&words, "packet-action"),
    })
}

fn collect_words<'a>(line: &'a ConfigLine, skip_keyword: bool, words: &mut Vec<&'a str>) {
    words.extend(line.text.split_whitespace().skip(usize::from(skip_keyword)));
    for child in active_children(line) {
        collect_words(child, false, words);
    }
}

/// `mac-move-limit <limit> packet-action <action>;` and `mac-move-limit interface <name> action-priority <n>;`, written
/// as lines or as a block.
fn parse_mac_move_limit(options: &ConfigLine) -> Option<SwitchOptionsMacMoveLimit> {
    let mut words = Vec::new();
    let mut found = false;
    for statement in
        active_children(options).filter(|c| c.text == "mac-move-limit" || c.arg("mac-move-limit").is_some())
    {
        found = true;
        collect_words(statement, true, &mut words);
    }
    if !found {
        return None;
    }
    let mut result = SwitchOptionsMacMoveLimit::default();
    let mut interface = None;
    let mut position = 0;
    while position < words.len() {
        match (words[position], words.get(position + 1)) {
            ("packet-action", Some(action)) => {
                result.packet_action = Some(action.to_string());
                position += 2;
            }
            ("interface", Some(name)) => {
                interface = Some(name.to_string());
                position += 2;
            }
            ("action-priority", Some(priority)) => {
                if let Some(interface) = &interface {
                    result.action_priorities.push(SwitchOptionsActionPriority {
                        interface: interface.clone(),
                        priority: priority.to_string(),
                    });
                }
                position += 2;
            }
            (word, _) => {
                if result.limit.is_none() && word.parse::<u64>().is_ok() {
                    result.limit = Some(word.to_string());
                }
                position += 1;
            }
        }
    }
    Some(result)
}

fn parse_vtep_source_interface(options: &ConfigLine) -> (Option<String>, Option<String>, Option<String>) {
    let Some(words) = statement_words(options, "vtep-source-interface") else {
        return (None, None, None);
    };
    let colored = |family: &str| {
        child_block(options, "vtep-source-interface")
            .and_then(|block| child_block(block, family))
            .and_then(|block| arg_of(block, "colored-tunnel-address"))
            .map(str::to_string)
    };
    let interface = words
        .iter()
        .find(|w| !matches!(**w, "inet" | "inet6"))
        .map(|w| w.to_string());
    (interface, colored("inet"), colored("inet6"))
}

/// Reads a `switch-options` block, from the top level or from a routing instance.
pub(crate) fn parse_switch_options(options: &ConfigLine) -> SwitchOptions {
    let field = |keyword: &str| arg_of(options, keyword).map(str::to_string);
    let policies =
        |keyword: &str| -> Vec<String> { args_of(options, keyword).into_iter().flat_map(list_values).collect() };
    let target_both = arg_of(options, "vrf-target");
    let target_block = child_block(options, "vrf-target");
    let target = |direction: &str| -> Option<String> {
        target_both
            .filter(|t| *t != "auto")
            .or_else(|| target_block.and_then(|block| arg_of(block, direction)))
            .map(str::to_string)
    };
    let (vtep_source_interface, inet, inet6) = parse_vtep_source_interface(options);
    SwitchOptions {
        vtep_source_interface,
        vtep_colored_tunnel_address_inet: inet,
        vtep_colored_tunnel_address_inet6: inet6,
        remote_vtep_list: policies("remote-vtep-list"),
        route_distinguisher: field("route-distinguisher"),
        vrf_target_import: target("import"),
        vrf_target_export: target("export"),
        vrf_target_auto: target_both == Some("auto") || target_block.is_some_and(|block| has_leaf(block, "auto")),
        vrf_import_policies: policies("vrf-import"),
        vrf_export_policies: policies("vrf-export"),
        service_id: field("service-id"),
        fabric_esi: named_children(options, "fabric-esi")
            .next()
            .map(|(esi, block)| SwitchOptionsFabricEsi {
                esi: split_name(esi).0.to_string(),
                no_install_host_route: has_leaf(block, "no-install-host-route"),
            }),
        mac_statistics: has_leaf(options, "mac-statistics"),
        no_mac_learning: has_leaf(options, "no-mac-learning"),
        mac_table_size: mac_limit(options, "mac-table-size"),
        interface_mac_limit: mac_limit(options, "interface-mac-limit"),
        interfaces: parse_interfaces(options),
        mac_ip_table_size: field("mac-ip-table-size"),
        interface_mac_ip_limit: field("interface-mac-ip-limit"),
        mac_move_limit: parse_mac_move_limit(options),
        no_mac_aging: has_leaf(options, "no-mac-aging"),
        no_mac_ip_snooping: has_leaf(options, "no-mac-ip-snooping"),
        redundant_trunk_groups: parse_redundant_trunk_groups(options),
        unknown_unicast_forwarding: parse_unknown_unicast_forwarding(options),
        voip: parse_voip(options),
        mac_notification: child_block(options, "mac-notification").is_some(),
        mac_notification_interval: child_block(options, "mac-notification")
            .and_then(|block| arg_of(block, "notification-interval"))
            .map(str::to_string),
    }
}

/// Returns the top-level `switch-options` block, or `None` if there is none.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::switch_options::switch_options;
///
/// let config = juniper::parse_braces("switch-options {\n    vtep-source-interface lo0.0;\n}\n");
/// assert_eq!(switch_options(&config).unwrap().vtep_source_interface.as_deref(), Some("lo0.0"));
/// ```
pub fn switch_options(config: &Config) -> Option<SwitchOptions> {
    top_level(config, "switch-options").map(parse_switch_options)
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    fn options(body: &str) -> SwitchOptions {
        switch_options(&juniper::parse_braces(&format!("switch-options {{\n{body}\n}}\n"))).unwrap()
    }

    // Adapted from the CLI Reference page of static-remote-vtep-list, Sample Configuration 2 From QFX5XXX Switch (the
    // `switch-options` block); see the README "Sources".
    #[test]
    fn reads_the_cli_reference_static_vxlan_sample() {
        let options = options("    vtep-source-interface lo0.0;\n    remote-vtep-list [ 10.1.1.1 10.1.1.2 ];");
        assert_eq!(options.vtep_source_interface.as_deref(), Some("lo0.0"));
        assert_eq!(options.remote_vtep_list, ["10.1.1.1", "10.1.1.2"]);
        assert!(options.route_distinguisher.is_none() && options.interfaces.is_empty());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_evpn_identity_statements() {
        let options = options(
            r#"
    vtep-source-interface lo0.0;
    route-distinguisher 192.0.2.1:100;
    vrf-import IMPORT-POLICY;
    vrf-export [ EXPORT-A EXPORT-B ];
    vrf-target {
        import target:65000:1;
        export target:65000:2;
    }
    service-id 5;
    fabric-esi 00:11:22:33:44:55:66:77:88:99 {
        no-install-host-route;
    }
"#,
        );
        assert_eq!(options.route_distinguisher.as_deref(), Some("192.0.2.1:100"));
        assert_eq!(options.vrf_import_policies, ["IMPORT-POLICY"]);
        assert_eq!(options.vrf_export_policies, ["EXPORT-A", "EXPORT-B"]);
        assert_eq!(options.vrf_target_import.as_deref(), Some("target:65000:1"));
        assert_eq!(options.vrf_target_export.as_deref(), Some("target:65000:2"));
        assert!(!options.vrf_target_auto);
        assert_eq!(options.service_id.as_deref(), Some("5"));
        let esi = options.fabric_esi.unwrap();
        assert_eq!(esi.esi, "00:11:22:33:44:55:66:77:88:99");
        assert!(esi.no_install_host_route);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_vrf_target_forms() {
        let both = options("    vrf-target target:65000:9;");
        assert_eq!(both.vrf_target_import.as_deref(), Some("target:65000:9"));
        assert_eq!(both.vrf_target_export.as_deref(), Some("target:65000:9"));
        let auto = options("    vrf-target auto;");
        assert!(auto.vrf_target_auto && auto.vrf_target_import.is_none());
        let block = options("    vrf-target {\n        auto;\n    }");
        assert!(block.vrf_target_auto);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_mac_statements() {
        let options = options(
            r#"
    mac-statistics;
    no-mac-learning;
    mac-table-size 10000 {
        packet-action drop;
    }
    interface-mac-limit 50 {
        packet-action drop;
    }
    interface ge-0/0/1.0 {
        mac-pinning;
        no-mac-learning;
        mac-learning-priority 100 packet-action discard;
        interface-mac-limit 20;
    }
    interface ge-0/0/2.0;
"#,
        );
        assert!(options.mac_statistics && options.no_mac_learning);
        let table = options.mac_table_size.unwrap();
        assert_eq!(
            (table.limit.as_deref(), table.packet_action.as_deref()),
            (Some("10000"), Some("drop"))
        );
        let per_interface = options.interface_mac_limit.unwrap();
        assert_eq!(per_interface.limit.as_deref(), Some("50"));
        assert_eq!(per_interface.packet_action.as_deref(), Some("drop"));
        let first = &options.interfaces[0];
        assert_eq!(first.name, "ge-0/0/1.0");
        assert!(first.mac_pinning && first.no_mac_learning);
        assert_eq!(first.mac_learning_priority.as_deref(), Some("100"));
        assert_eq!(first.mac_learning_priority_packet_action.as_deref(), Some("discard"));
        let limit = first.interface_mac_limit.as_ref().unwrap();
        assert_eq!(
            (limit.limit.as_deref(), limit.packet_action.as_deref()),
            (Some("20"), None)
        );
        assert_eq!(options.interfaces[1].name, "ge-0/0/2.0");
        assert!(!options.interfaces[1].mac_pinning && options.interfaces[1].interface_mac_limit.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_vlan_level_statements() {
        let options = options(
            r#"
    mac-ip-table-size 2000;
    interface-mac-ip-limit 50;
    no-mac-aging;
    no-mac-ip-snooping;
    mac-move-limit 5 packet-action drop-and-log;
    interface ge-0/0/1.0 {
        no-mac-aging;
        static-mac 00:11:22:33:44:55 {
            vlan-id 100;
        }
        static-mac 00:11:22:33:44:66 vlan-id 200;
        static-mac-ip 192.0.2.10 {
            mac-address [ 00:aa:bb:cc:dd:01 00:aa:bb:cc:dd:02 ];
        }
        static-mac-ip 2001:db8::10 {
            mac-address 00:aa:bb:cc:dd:03;
            router;
        }
    }
"#,
        );
        assert_eq!(options.mac_ip_table_size.as_deref(), Some("2000"));
        assert_eq!(options.interface_mac_ip_limit.as_deref(), Some("50"));
        assert!(options.no_mac_aging && options.no_mac_ip_snooping);
        let moves = options.mac_move_limit.unwrap();
        assert_eq!(moves.limit.as_deref(), Some("5"));
        assert_eq!(moves.packet_action.as_deref(), Some("drop-and-log"));
        assert!(moves.action_priorities.is_empty());
        let interface = &options.interfaces[0];
        assert!(interface.no_mac_aging);
        assert_eq!(interface.static_macs.len(), 2);
        assert_eq!(interface.static_macs[0].address, "00:11:22:33:44:55");
        assert_eq!(interface.static_macs[0].vlan_id.as_deref(), Some("100"));
        assert_eq!(interface.static_macs[1].vlan_id.as_deref(), Some("200"));
        assert_eq!(interface.static_mac_ips[0].address, "192.0.2.10");
        assert_eq!(
            interface.static_mac_ips[0].mac_addresses,
            ["00:aa:bb:cc:dd:01", "00:aa:bb:cc:dd:02"]
        );
        assert!(!interface.static_mac_ips[0].router);
        assert_eq!(interface.static_mac_ips[1].mac_addresses, ["00:aa:bb:cc:dd:03"]);
        assert!(interface.static_mac_ips[1].router);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_mac_move_limit_action_priorities() {
        let line_form = options("    mac-move-limit interface ge-0/0/1.0 action-priority 2;\n    mac-move-limit interface ge-0/0/2.0 action-priority 9;");
        let moves = line_form.mac_move_limit.unwrap();
        assert_eq!(moves.limit, None);
        assert_eq!(moves.action_priorities.len(), 2);
        assert_eq!(moves.action_priorities[0].interface, "ge-0/0/1.0");
        assert_eq!(moves.action_priorities[0].priority, "2");
        assert_eq!(moves.action_priorities[1].priority, "9");
        let block = options("    mac-move-limit {\n        10;\n        packet-action shutdown;\n        interface ge-0/0/3.0 {\n            action-priority 1;\n        }\n    }");
        let moves = block.mac_move_limit.unwrap();
        assert_eq!(moves.limit.as_deref(), Some("10"));
        assert_eq!(moves.packet_action.as_deref(), Some("shutdown"));
        assert_eq!(moves.action_priorities[0].interface, "ge-0/0/3.0");
        assert!(options("    mac-statistics;").mac_move_limit.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_mac_notification() {
        let configured = options(
            "    mac-notification {\n        notification-interval 60;\n    }\n    interface ge-0/0/3 {\n        no-mac-notification;\n    }\n    interface ge-0/0/4;",
        );
        assert!(configured.mac_notification);
        assert_eq!(configured.mac_notification_interval.as_deref(), Some("60"));
        assert!(configured.interfaces[0].no_mac_notification && !configured.interfaces[1].no_mac_notification);
        let default = options("    mac-notification;");
        assert!(default.mac_notification && default.mac_notification_interval.is_none());
        assert!(!options("    mac-statistics;").mac_notification);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_colored_tunnel_addresses() {
        let options = options("    vtep-source-interface {\n        lo0.0;\n        inet {\n            colored-tunnel-address 192.0.2.9;\n        }\n        inet6 {\n            colored-tunnel-address 2001:db8::9;\n        }\n    }");
        assert_eq!(options.vtep_source_interface.as_deref(), Some("lo0.0"));
        assert_eq!(options.vtep_colored_tunnel_address_inet.as_deref(), Some("192.0.2.9"));
        assert_eq!(
            options.vtep_colored_tunnel_address_inet6.as_deref(),
            Some("2001:db8::9")
        );
    }

    #[test]
    fn switch_options_is_optional() {
        assert!(switch_options(&juniper::parse_braces("system {\n    host-name r1;\n}\n")).is_none());
    }
}
