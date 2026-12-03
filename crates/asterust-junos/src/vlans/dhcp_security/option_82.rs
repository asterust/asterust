//! `option-82`
//! `vlans { <name> { forwarding-options { dhcp-security { option-82 { ... } } } } }`.
//!
//! # See also
//!
//! - [option-82](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/option-82-edit-vlans.html)
//! - [circuit-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/circuit-id-edit-ethernet-switching-options-port-security.html)
//! - [prefix (Circuit ID for Option 82)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/prefix-edit-ethernet-switching-options-circuit-id-port-security.html)
//! - [remote-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/remote-id-edit-ethernet-switching-options-port-security.html)
//! - [host-name (Option 82)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/host-name-edit-option-82.html)
//! - [mac (Option 82)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-edit-option-82.html)

use super::{names, scope};
use crate::{arg_of, child_block, has_leaf};
use asterust::config::ConfigLine;

/// The `circuit-id` suboption of option 82.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanOption82CircuitId {
    /// The `prefix`: `host-name`, `logical-system-name` and `routing-instance-name`.
    pub prefix: Vec<String>,
    /// `device` or `logical`; empty when `use-interface-description` is written without a value.
    pub use_interface_description: Option<String>,
    pub use_vlan_id: bool,
}

/// The `remote-id` suboption of option 82.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanOption82RemoteId {
    /// `host-name`: the host name of the switch is the remote ID.
    pub host_name: bool,
    /// `mac`: the MAC address of the port connected to the client is the remote ID.
    pub mac: bool,
    /// `hostname`, `mac` or `none`.
    pub prefix: Option<String>,
    /// `device` or `logical`; empty when `use-interface-description` is written without a value.
    pub use_interface_description: Option<String>,
    pub use_string: Option<String>,
}

/// The `option-82` statement: the switch inserts DHCP relay agent information in DHCP requests.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanOption82 {
    pub circuit_id: Option<VlanOption82CircuitId>,
    pub remote_id: Option<VlanOption82RemoteId>,
    /// The `use-string` of `vendor-id`.
    pub vendor_id_use_string: Option<String>,
}

pub(super) fn parse_option_82(option: &ConfigLine) -> VlanOption82 {
    VlanOption82 {
        circuit_id: child_block(option, "circuit-id").map(|circuit| VlanOption82CircuitId {
            prefix: names(circuit, "prefix"),
            use_interface_description: scope(circuit, "use-interface-description"),
            use_vlan_id: has_leaf(circuit, "use-vlan-id"),
        }),
        remote_id: child_block(option, "remote-id").map(|remote| VlanOption82RemoteId {
            host_name: has_leaf(remote, "host-name") || arg_of(remote, "host-name").is_some(),
            mac: has_leaf(remote, "mac"),
            prefix: arg_of(remote, "prefix").map(str::to_string),
            use_interface_description: scope(remote, "use-interface-description"),
            use_string: arg_of(remote, "use-string").map(str::to_string),
        }),
        vendor_id_use_string: child_block(option, "vendor-id")
            .and_then(|vendor| arg_of(vendor, "use-string"))
            .map(str::to_string),
    }
}
