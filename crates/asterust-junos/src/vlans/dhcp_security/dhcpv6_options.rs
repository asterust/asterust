//! `dhcpv6-options`
//! `vlans { <name> { forwarding-options { dhcp-security { dhcpv6-options { ... } } } } }`.
//!
//! The DHCPv6 options a switch acting as a lightweight DHCPv6 relay agent inserts.
//!
//! # See also
//!
//! - [dhcpv6-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcpv6-options-edit-dhcp-security.html)
//! - [lightweight-dhcpv6-relay](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/lightweight-dhcpv6-relay-edit-dhcp-security.html)
//! - [option-16](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/option-16-edit-dhcp-security.html)
//! - [option-18](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/option-18-edit-dhcp-security.html)
//! - [option-37](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/option-37-edit-dhcp-security.html)
//! - [option-79](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/option-79-edit-dhcp-security.html)
//! - [prefix (DHCPv6 Options)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/prefix-edit-dhcp-security.html)
//! - [use-interface-index](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/use-interface-index-edit-dhcp-security.html)
//! - [use-interface-name](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/use-interface-name-edit-dhcpv6-options.html)
//! - [Using Lightweight DHCPv6 Relay Agent (LDRA)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/security-services/topics/task/port-security-dhcpv6-options-ldra-cli.html), for the example behind the test

use super::{names, scope};
use crate::{arg_of, child_block, has_leaf};
use asterust::config::ConfigLine;

/// `option-18` (Interface ID) or `option-37` (Remote ID).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanDhcpv6RelayOption {
    /// The `prefix`: `host-name`, `logical-system-name`, `routing-instance-name`, `vlan-id` and `vlan-name`.
    pub prefix: Vec<String>,
    pub use_interface_mac: bool,
    /// `device` or `logical`.
    pub use_interface_index: Option<String>,
    /// `device` or `logical`.
    pub use_interface_description: Option<String>,
    /// `device` or `logical`.
    pub use_interface_name: Option<String>,
    pub use_string: Option<String>,
}

/// The `dhcpv6-options` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanDhcpv6Options {
    /// `light-weight-dhcpv6-relay`, also written `lightweight-dhcpv6-relay`.
    pub lightweight_relay: bool,
    /// `option-16` (Vendor ID) is configured.
    pub option_16: bool,
    /// The `use-string` of `option-16`.
    pub option_16_use_string: Option<String>,
    pub option_18: Option<VlanDhcpv6RelayOption>,
    pub option_37: Option<VlanDhcpv6RelayOption>,
    /// `option-79`: the client link layer option.
    pub option_79: bool,
}

fn parse_relay_option(option: &ConfigLine) -> VlanDhcpv6RelayOption {
    VlanDhcpv6RelayOption {
        prefix: names(option, "prefix"),
        use_interface_mac: has_leaf(option, "use-interface-mac"),
        use_interface_index: scope(option, "use-interface-index"),
        use_interface_description: scope(option, "use-interface-description"),
        use_interface_name: scope(option, "use-interface-name"),
        use_string: arg_of(option, "use-string").map(str::to_string),
    }
}

/// `relay_outside`: the relay agent statement is written next to `dhcpv6-options`, as the LDRA guide does.
pub(super) fn parse_dhcpv6_options(options: &ConfigLine, relay_outside: bool) -> VlanDhcpv6Options {
    let option_16 = child_block(options, "option-16");
    VlanDhcpv6Options {
        lightweight_relay: relay_outside
            || has_leaf(options, "light-weight-dhcpv6-relay")
            || has_leaf(options, "lightweight-dhcpv6-relay"),
        option_16: option_16.is_some(),
        option_16_use_string: option_16
            .and_then(|block| arg_of(block, "use-string"))
            .map(str::to_string),
        option_18: child_block(options, "option-18").map(parse_relay_option),
        option_37: child_block(options, "option-37").map(parse_relay_option),
        option_79: has_leaf(options, "option-79"),
    }
}
