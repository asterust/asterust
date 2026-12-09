//! `interface`
//! `switch-options { interface <name> { ... } }`.
//!
//! # See also
//!
//! - [mac-pinning](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-pinning.html)
//! - [mac-learning-priority](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-learning-priority.html)
//! - [interface-mac-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-mac-limit-edit-bridge-domains-edit-switch-options.html)
//! - [no-mac-learning](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-mac-learning-edit-bridge-domains-edit-switch-options.html)

use super::{mac_limit, SwitchOptionsMacLimit};
use crate::{has_leaf, named_children, statement_words, value_after};
use asterust::config::ConfigLine;

/// An `interface <name>` of `switch-options`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SwitchOptionsInterface {
    pub name: String,
    pub mac_pinning: bool,
    pub no_mac_learning: bool,
    /// 1 through 65535, from `mac-learning-priority <value> packet-action <action>`.
    pub mac_learning_priority: Option<String>,
    /// `discard`, the action for packets that arrive on an interface of lower priority.
    pub mac_learning_priority_packet_action: Option<String>,
    pub interface_mac_limit: Option<SwitchOptionsMacLimit>,
}

pub(super) fn parse_interfaces(options: &ConfigLine) -> Vec<SwitchOptionsInterface> {
    named_children(options, "interface")
        .map(|(name, interface)| {
            let priority = statement_words(interface, "mac-learning-priority");
            SwitchOptionsInterface {
                name: name.to_string(),
                mac_pinning: has_leaf(interface, "mac-pinning"),
                no_mac_learning: has_leaf(interface, "no-mac-learning"),
                mac_learning_priority: priority.as_ref().and_then(|words| words.first().map(|w| w.to_string())),
                mac_learning_priority_packet_action: priority
                    .as_ref()
                    .and_then(|words| value_after(words, "packet-action")),
                interface_mac_limit: mac_limit(interface, "interface-mac-limit"),
            }
        })
        .collect()
}
