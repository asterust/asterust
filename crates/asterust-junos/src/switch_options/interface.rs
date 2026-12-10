//! `interface`
//! `switch-options { interface <name> { ... } }`.
//!
//! # See also
//!
//! - [mac-pinning](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-pinning.html)
//! - [mac-learning-priority](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-learning-priority.html)
//! - [interface-mac-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-mac-limit-edit-bridge-domains-edit-switch-options.html)
//! - [static-mac](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-mac-edit-bridge-domains.html)
//! - [static-mac-ip](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-mac-ip-edit-vlans-switch-options-interface.html)
//! - [no-mac-aging](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-mac-aging-edit-vlans-switch-options.html)
//! - [no-mac-learning](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-mac-learning-edit-bridge-domains-edit-switch-options.html)

use super::{mac_limit, SwitchOptionsMacLimit};
use crate::{
    active_children, args_of, has_leaf, list_values, named_children, split_name, statement_words, value_after,
};
use asterust::config::ConfigLine;

/// A `static-mac <address>` of an interface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsStaticMac {
    pub address: String,
    pub vlan_id: Option<String>,
}

/// A `static-mac-ip <ip-address>` of an interface: a static IP to MAC binding.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsStaticMacIp {
    pub address: String,
    /// Up to eight MAC addresses.
    pub mac_addresses: Vec<String>,
    /// The router flag for IPv6 addresses.
    pub router: bool,
}

/// An `interface <name>` of `switch-options`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsInterface {
    pub name: String,
    pub mac_pinning: bool,
    pub no_mac_learning: bool,
    pub no_mac_notification: bool,
    /// 1 through 65535, from `mac-learning-priority <value> packet-action <action>`.
    pub mac_learning_priority: Option<String>,
    /// `discard`, the action for packets that arrive on an interface of lower priority.
    pub mac_learning_priority_packet_action: Option<String>,
    pub interface_mac_limit: Option<SwitchOptionsMacLimit>,
    /// `no-mac-aging` (EX Series).
    pub no_mac_aging: bool,
    pub static_macs: Vec<SwitchOptionsStaticMac>,
    pub static_mac_ips: Vec<SwitchOptionsStaticMacIp>,
}

fn static_macs(interface: &ConfigLine) -> Vec<SwitchOptionsStaticMac> {
    active_children(interface)
        .filter_map(|statement| statement.arg("static-mac").map(|arg| (arg, statement)))
        .map(|(arg, statement)| {
            // `static-mac <address> { vlan-id <id>; }` or `static-mac <address> vlan-id <id>;`.
            let (address, rest) = split_name(arg);
            let words: Vec<&str> = rest
                .split_whitespace()
                .chain(active_children(statement).flat_map(|child| child.text.split_whitespace()))
                .collect();
            SwitchOptionsStaticMac {
                address: address.to_string(),
                vlan_id: value_after(&words, "vlan-id"),
            }
        })
        .collect()
}

fn static_mac_ips(interface: &ConfigLine) -> Vec<SwitchOptionsStaticMacIp> {
    named_children(interface, "static-mac-ip")
        .map(|(address, binding)| SwitchOptionsStaticMacIp {
            address: address.to_string(),
            mac_addresses: args_of(binding, "mac-address")
                .into_iter()
                .flat_map(list_values)
                .collect(),
            router: has_leaf(binding, "router"),
        })
        .collect()
}

pub(super) fn parse_interfaces(options: &ConfigLine) -> Vec<SwitchOptionsInterface> {
    named_children(options, "interface")
        .map(|(name, interface)| {
            let priority = statement_words(interface, "mac-learning-priority");
            SwitchOptionsInterface {
                name: name.to_string(),
                mac_pinning: has_leaf(interface, "mac-pinning"),
                no_mac_learning: has_leaf(interface, "no-mac-learning"),
                no_mac_notification: has_leaf(interface, "no-mac-notification"),
                mac_learning_priority: priority.as_ref().and_then(|words| words.first().map(|w| w.to_string())),
                mac_learning_priority_packet_action: priority
                    .as_ref()
                    .and_then(|words| value_after(words, "packet-action")),
                interface_mac_limit: mac_limit(interface, "interface-mac-limit"),
                no_mac_aging: has_leaf(interface, "no-mac-aging"),
                static_macs: static_macs(interface),
                static_mac_ips: static_mac_ips(interface),
            }
        })
        .collect()
}
