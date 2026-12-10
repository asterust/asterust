//! `ethernet-switching-options`
//! `ethernet-switching-options { ... }`.
//!
//! The Q-in-Q EtherType, the per-interface MAC learning and notification settings, the MAC lookup length and aging, MAC
//! notification, nonstop bridging, port error disable, storm control, analyzers, static MAC addresses, redundant trunk groups, unknown unicast
//! forwarding, VoIP, port security (`secure-access-port`) and traceoptions. The legacy
//! `bpdu-block` (which has no statement page; `protocols layer2-control` replaces it) are not extracted so far.
//!
//! # See also
//!
//! - [ethernet-switching-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ethernet-switching-options.html)
//! - [dot1q-tunneling](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dot1q-tunneling-edit-ethernet-switching-options-qinq-ex-series.html)
//! - [ether-type (VLAN)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ether-type-edit-vlans-qinq-ex-series.html)
//! - [interfaces (Q-in-Q Tunneling)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interfaces-edit-ethernet-switching-options-bridging-ex-series.html)
//! - [interfaces (QFX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interfaces-edit-ethernet-switching-options-qfx-series.html)
//! - [mac-lookup-length](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-lookup-length-edit-ethernet-switching-options.html)
//! - [mac-notification](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-notification-edit-ethernet-switching-options-bridging.html)
//! - [notification-interval](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/notification-interval-edit-ethernet-switching-options-bridging.html)
//! - [mac-table-aging-time](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-table-aging-time-bridging.html)
//! - [nonstop-bridging](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/nonstop-bridging-edit-ethernet-switching-options.html)
//! - [port-error-disable](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/port-error-disable-edit-ethernet-switching-options-port-security.html)
//! - [disable-timeout (EX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/disable-timeout-port-error-disable-edit-ethernet-switching-options-ex-series.html)
//! - [disable-timeout (QFX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/disable-timeout-edit-ethernet-switching-options-port-error-disable-qfx-series.html)
//! - [traceoptions (EX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/traceoptions-edit-ethernet-switching-options.html)
//! - [traceoptions (QFX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/traceoptions-edit-ethernet-switching-options-qfx-series.html)

mod secure_access_port;
mod static_mac;
mod storm_control;

pub use secure_access_port::{
    SecureAccessInterface, SecureAccessLimit, SecureAccessPort, SecureAccessVlan, SecureCircuitId, SecureExamineFip,
    SecureOption82, SecureRemoteId, SecureStaticBinding, SnoopingFile,
};
pub use static_mac::StaticMac;
pub use storm_control::{StormControl, StormControlInterface};

use crate::analyzer::{parse_analyzers, Analyzer};
use crate::protocols::traceoptions::{parse_traceoptions, Traceoptions};
use crate::switch_options::{
    parse_redundant_trunk_groups, parse_unknown_unicast_forwarding, parse_voip, RedundantTrunkGroup,
    UnknownUnicastForwarding, VoipInterface,
};
use crate::{arg_of, child_block, has_leaf, named_children, top_level};
use asterust::config::{Config, ConfigLine};
use secure_access_port::parse_secure_access_port;
use static_mac::parse_static_macs;
use storm_control::parse_storm_control;

/// An `interfaces <name>` of `ethernet-switching-options`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthernetSwitchingInterface {
    pub name: String,
    pub no_mac_learning: bool,
    pub no_mac_notification: bool,
}

/// The `ethernet-switching-options` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct EthernetSwitchingOptions {
    /// The `ether-type` of `dot1q-tunneling`: `0x8100`, `0x88a8` or `0x9100`.
    pub dot1q_tunneling_ether_type: Option<String>,
    pub interfaces: Vec<EthernetSwitchingInterface>,
    /// 4, 8 or 12 hash indexes.
    pub mac_lookup_length: Option<String>,
    /// `mac-notification` is configured, even without an interval.
    pub mac_notification: bool,
    /// Seconds; 30 when `mac-notification` has no interval.
    pub mac_notification_interval: Option<String>,
    pub mac_table_aging_time: Option<String>,
    pub nonstop_bridging: bool,
    /// The `disable-timeout` of `port-error-disable`.
    pub port_error_disable_timeout: Option<String>,
    /// The port mirroring analyzers of switches without the Enhanced Layer 2 Software.
    pub analyzers: Vec<Analyzer>,
    pub storm_control: Option<StormControl>,
    pub static_macs: Vec<StaticMac>,
    /// The port security of switches with the original CLI.
    pub secure_access_port: Option<SecureAccessPort>,
    pub redundant_trunk_groups: Vec<RedundantTrunkGroup>,
    pub unknown_unicast_forwarding: Vec<UnknownUnicastForwarding>,
    pub voip: Vec<VoipInterface>,
    pub traceoptions: Option<Traceoptions>,
}

fn parse_interfaces(options: &ConfigLine) -> Vec<EthernetSwitchingInterface> {
    named_children(options, "interfaces")
        .map(|(name, interface)| EthernetSwitchingInterface {
            name: name.to_string(),
            no_mac_learning: has_leaf(interface, "no-mac-learning"),
            no_mac_notification: has_leaf(interface, "no-mac-notification"),
        })
        .collect()
}

fn parse_ethernet_switching_options(options: &ConfigLine) -> EthernetSwitchingOptions {
    let notification = child_block(options, "mac-notification");
    EthernetSwitchingOptions {
        dot1q_tunneling_ether_type: child_block(options, "dot1q-tunneling")
            .and_then(|block| arg_of(block, "ether-type"))
            .map(str::to_string),
        interfaces: parse_interfaces(options),
        mac_lookup_length: arg_of(options, "mac-lookup-length").map(str::to_string),
        mac_notification: notification.is_some(),
        mac_notification_interval: notification
            .and_then(|block| arg_of(block, "notification-interval"))
            .map(str::to_string),
        mac_table_aging_time: arg_of(options, "mac-table-aging-time")
            .and_then(|value| value.split_whitespace().next())
            .map(str::to_string),
        nonstop_bridging: has_leaf(options, "nonstop-bridging"),
        port_error_disable_timeout: child_block(options, "port-error-disable")
            .and_then(|block| arg_of(block, "disable-timeout"))
            .map(str::to_string),
        analyzers: parse_analyzers(options),
        static_macs: parse_static_macs(options),
        secure_access_port: child_block(options, "secure-access-port").map(parse_secure_access_port),
        redundant_trunk_groups: parse_redundant_trunk_groups(options),
        unknown_unicast_forwarding: parse_unknown_unicast_forwarding(options),
        voip: parse_voip(options),
        storm_control: child_block(options, "storm-control").map(parse_storm_control),
        traceoptions: parse_traceoptions(options),
    }
}

/// Returns the top-level `ethernet-switching-options` block, or `None` if there is none.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::ethernet_switching_options::ethernet_switching_options;
///
/// let config = juniper::parse_braces("ethernet-switching-options {\n    nonstop-bridging;\n}\n");
/// assert!(ethernet_switching_options(&config).unwrap().nonstop_bridging);
/// ```
pub fn ethernet_switching_options(config: &Config) -> Option<EthernetSwitchingOptions> {
    top_level(config, "ethernet-switching-options").map(parse_ethernet_switching_options)
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    fn options(body: &str) -> EthernetSwitchingOptions {
        ethernet_switching_options(&juniper::parse_braces(&format!(
            "ethernet-switching-options {{\n{body}\n}}\n"
        )))
        .unwrap()
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_global_statements() {
        let options = options(
            r#"
    dot1q-tunneling {
        ether-type 0x88a8;
    }
    interfaces ge-0/0/3.0 {
        no-mac-learning;
        no-mac-notification;
    }
    interfaces ge-0/0/4.0 {
        no-mac-learning;
    }
    mac-lookup-length 8;
    mac-notification {
        notification-interval 60;
    }
    mac-table-aging-time 600;
    nonstop-bridging;
    port-error-disable {
        disable-timeout 120;
    }
"#,
        );
        assert_eq!(options.dot1q_tunneling_ether_type.as_deref(), Some("0x88a8"));
        assert_eq!(options.interfaces.len(), 2);
        assert!(options.interfaces[0].no_mac_learning && options.interfaces[0].no_mac_notification);
        assert!(options.interfaces[1].no_mac_learning && !options.interfaces[1].no_mac_notification);
        assert_eq!(options.mac_lookup_length.as_deref(), Some("8"));
        assert!(options.mac_notification);
        assert_eq!(options.mac_notification_interval.as_deref(), Some("60"));
        assert_eq!(options.mac_table_aging_time.as_deref(), Some("600"));
        assert!(options.nonstop_bridging);
        assert_eq!(options.port_error_disable_timeout.as_deref(), Some("120"));
        assert!(options.traceoptions.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_defaults_and_absent_statements() {
        let enabled = options("    mac-notification;");
        assert!(enabled.mac_notification && enabled.mac_notification_interval.is_none());
        let empty = options("    nonstop-bridging;");
        assert!(!empty.mac_notification && empty.interfaces.is_empty() && empty.dot1q_tunneling_ether_type.is_none());
        let block = options("    mac-table-aging-time 300 {\n    }");
        assert_eq!(block.mac_table_aging_time.as_deref(), Some("300"));
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_traceoptions() {
        let trace = options("    traceoptions {\n        file eso.log size 1m;\n        flag all;\n    }")
            .traceoptions
            .unwrap();
        assert_eq!(trace.file.as_deref(), Some("eso.log"));
        assert_eq!(trace.size.as_deref(), Some("1m"));
        assert_eq!(trace.flags[0].name, "all");
    }
}
