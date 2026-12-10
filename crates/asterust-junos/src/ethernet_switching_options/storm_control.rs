//! `storm-control`
//! `ethernet-switching-options { storm-control { ... } }`.
//!
//! Storm control of switches that do not use the Enhanced Layer 2 Software; those that do configure it with
//! `forwarding-options storm-control-profiles`.
//!
//! # See also
//!
//! - [storm-control (switch)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/storm-control-rate-limiting.html)
//! - [action-shutdown](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/action-shutdown-storm-control-rate-limiting-edit-ethernet-switching-options-ex-series.html)
//! - [interface (Storm Control)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-rate-limiting.html)
//! - [bandwidth](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bandwidth-rate-limiting.html)
//! - [level](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/level-rate-limiting.html)
//! - [multicast](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/multicast-edit-ethernet-switching-options.html)
//! - [no-broadcast](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-broadcast-rate-limiting.html)
//! - [no-multicast](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-multicast-edit-ethernet-switching-options.html)
//! - [no-registered-multicast](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-registered-multicast-edit-ethernet-switching-options.html)
//! - [no-unknown-unicast](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-unknown-unicast-rate-limiting.html)
//! - [no-unregistered-multicast](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-unregistered-multicast-edit-ethernet-switching-options.html)
//! - [Example: Using Storm Control to Prevent Network Outages](https://networkingdocs.hpe.com/documentation/us/en/software/junos/security-services/topics/topic-map/using-storm-control-to-prevent-network-outages.html), for the example behind the test

use crate::{arg_of, has_leaf, named_children};
use asterust::config::ConfigLine;

/// An `interface <name>` of `storm-control`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct StormControlInterface {
    /// The interface name or `all`.
    pub name: String,
    /// The allowed combined traffic, in kilobits per second.
    pub bandwidth: Option<String>,
    /// The allowed combined traffic, as a percentage of the bandwidth.
    pub level: Option<String>,
    pub multicast: bool,
    pub no_broadcast: bool,
    pub no_multicast: bool,
    pub no_registered_multicast: bool,
    pub no_unknown_unicast: bool,
    pub no_unregistered_multicast: bool,
}

/// The `storm-control` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct StormControl {
    /// Disable an interface that exceeds the level instead of dropping packets.
    pub action_shutdown: bool,
    pub interfaces: Vec<StormControlInterface>,
}

pub(super) fn parse_storm_control(storm_control: &ConfigLine) -> StormControl {
    StormControl {
        action_shutdown: has_leaf(storm_control, "action-shutdown"),
        interfaces: named_children(storm_control, "interface")
            .map(|(name, interface)| StormControlInterface {
                name: name.to_string(),
                bandwidth: arg_of(interface, "bandwidth").map(str::to_string),
                level: arg_of(interface, "level").map(str::to_string),
                multicast: has_leaf(interface, "multicast"),
                no_broadcast: has_leaf(interface, "no-broadcast"),
                no_multicast: has_leaf(interface, "no-multicast"),
                no_registered_multicast: has_leaf(interface, "no-registered-multicast"),
                no_unknown_unicast: has_leaf(interface, "no-unknown-unicast"),
                no_unregistered_multicast: has_leaf(interface, "no-unregistered-multicast"),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use asterust::config::juniper;

    fn storm_control(body: &str) -> super::StormControl {
        ethernet_switching_options(&juniper::parse_braces(&format!(
            "ethernet-switching-options {{\n    storm-control {{\n{body}\n    }}\n}}\n"
        )))
        .unwrap()
        .storm_control
        .unwrap()
    }

    // Adapted from the Security Services Administration Guide, Example: Using Storm Control to Prevent Network Outages
    // (non-ELS), the `show storm-control` results; see the README "Sources".
    #[test]
    fn reads_the_guide_storm_control() {
        let storm_control = storm_control("        interface xe-0/0/0 {\n            bandwidth 5000000;\n        }");
        assert!(!storm_control.action_shutdown);
        assert_eq!(storm_control.interfaces.len(), 1);
        assert_eq!(storm_control.interfaces[0].name, "xe-0/0/0");
        assert_eq!(storm_control.interfaces[0].bandwidth.as_deref(), Some("5000000"));
        assert!(storm_control.interfaces[0].level.is_none() && !storm_control.interfaces[0].no_broadcast);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_traffic_types() {
        let storm_control = storm_control(
            r#"
        action-shutdown;
        interface all {
            level 60;
            multicast;
            no-broadcast;
            no-multicast;
            no-registered-multicast;
            no-unknown-unicast;
            no-unregistered-multicast;
        }
        interface ge-0/0/1.0;
"#,
        );
        assert!(storm_control.action_shutdown);
        let all = &storm_control.interfaces[0];
        assert_eq!((all.name.as_str(), all.level.as_deref()), ("all", Some("60")));
        assert!(all.multicast && all.no_broadcast && all.no_multicast);
        assert!(all.no_registered_multicast && all.no_unknown_unicast && all.no_unregistered_multicast);
        assert!(all.bandwidth.is_none());
        let bare = &storm_control.interfaces[1];
        assert!(bare.name == "ge-0/0/1.0" && !bare.multicast && !bare.no_unknown_unicast);
    }
}
