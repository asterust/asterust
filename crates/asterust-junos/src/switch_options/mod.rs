//! `switch-options`
//! `switch-options { ... }`, also inside a routing instance.
//!
//! The VXLAN tunnel source, the static remote VTEPs, the route distinguisher and targets of a virtual switch, and the
//! MAC table limits. The `authentication-whitelist`, `interface-shutdown-action`, `mac-notification`,
//! `network-isolation-profile`, `redundant-trunk-group`, `unknown-unicast-forwarding` and `voip` statements are not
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
//! - [packet-action](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/packet-action-edit-bridge-domains-edit-protocols-l2-learning-edit-switch-options.html)
//! - [static-remote-vtep-list](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-remote-vtep-list-edit-vlans-bridge-domains-vxlan.html), for the sample behind the test

mod interface;

pub use interface::SwitchOptionsInterface;

use crate::{
    arg_of, args_of, child_block, has_leaf, list_values, named_children, split_name, statement_words, top_level,
    value_after,
};
use asterust::config::{Config, ConfigLine};
use interface::parse_interfaces;

/// A limit with the action when it is exceeded: `mac-table-size <limit> { packet-action drop; }`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsMacLimit {
    pub limit: Option<String>,
    /// `drop`.
    pub packet_action: Option<String>,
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
}

/// `<keyword> <limit>;`, optionally with a block holding `packet-action <action>;`.
pub(crate) fn mac_limit(parent: &ConfigLine, keyword: &str) -> Option<SwitchOptionsMacLimit> {
    let words = statement_words(parent, keyword)?;
    Some(SwitchOptionsMacLimit {
        limit: words.first().filter(|w| **w != "packet-action").map(|w| w.to_string()),
        packet_action: value_after(&words, "packet-action"),
    })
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
