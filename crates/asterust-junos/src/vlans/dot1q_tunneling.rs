//! `dot1q-tunneling`
//! `vlans { <name> { dot1q-tunneling { ... } } }`.
//!
//! Q-in-Q tunneling of a service VLAN: the customer VLANs it accepts and, on EX Series switches that do not use the
//! Enhanced Layer 2 Software, the Layer 2 protocol tunneling (L2PT) of the VLAN. The global `ether-type` is under
//! `ethernet-switching-options` and is not extracted.
//!
//! # See also
//!
//! - [dot1q-tunneling](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dot1q-tunneling-edit-ethernet-switching-options-qinq-ex-series.html)
//! - [customer-vlans](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/customer-vlans-edit-vlans-qinq-ex-series.html)
//! - [layer2-protocol-tunneling](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/layer2-protocol-tunneling-edit-vlans-l2pt-ex-series.html)
//! - [drop-threshold](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/drop-threshold-edit-vlans-l2pt-ex-series.html)
//! - [shutdown-threshold](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/shutdown-threshold-edit-vlans-l2pt-ex-series.html)
//! - [Layer 2 Protocol Tunneling (L2PT)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/multicast-l2/topics/topic-map/layer-2-protocol-tunneling.html), for the example behind the test

use crate::{active_children, args_of, list_values, value_after};
use asterust::config::ConfigLine;

/// A protocol of `layer2-protocol-tunneling`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanLayer2ProtocolTunneling {
    /// `all` or the protocol, e.g. `stp`, `lldp` or `lacp`.
    pub protocol: String,
    /// Layer 2 PDUs per second before they are dropped, 1 through 1000.
    pub drop_threshold: Option<String>,
    /// Layer 2 PDUs per second before the interface is disabled, 1 through 1000.
    pub shutdown_threshold: Option<String>,
}

/// The `dot1q-tunneling` statement of a VLAN.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanDot1qTunneling {
    /// The accepted customer VLANs: an ID, a range such as `100-200`, or `native`.
    pub customer_vlans: Vec<String>,
    pub layer2_protocol_tunneling: Vec<VlanLayer2ProtocolTunneling>,
}

fn entry(protocol: &str, words: &[&str]) -> VlanLayer2ProtocolTunneling {
    VlanLayer2ProtocolTunneling {
        protocol: protocol.to_string(),
        drop_threshold: value_after(words, "drop-threshold"),
        shutdown_threshold: value_after(words, "shutdown-threshold"),
    }
}

/// Words of `line` after its first, then those of its children.
fn rest_words(line: &ConfigLine) -> Vec<&str> {
    line.text
        .split_whitespace()
        .skip(1)
        .chain(active_children(line).flat_map(|child| child.text.split_whitespace()))
        .collect()
}

/// `layer2-protocol-tunneling <protocol> ...;` or `layer2-protocol-tunneling { <protocol> { ... } }`.
fn parse_layer2_protocol_tunneling(tunneling: &ConfigLine) -> Vec<VlanLayer2ProtocolTunneling> {
    let mut protocols = Vec::new();
    for statement in active_children(tunneling) {
        if statement.text == "layer2-protocol-tunneling" {
            for child in active_children(statement) {
                if let Some(protocol) = child.text.split_whitespace().next() {
                    protocols.push(entry(protocol, &rest_words(child)));
                }
            }
        } else if let Some(arg) = statement.arg("layer2-protocol-tunneling") {
            let mut words = arg.split_whitespace();
            if let Some(protocol) = words.next() {
                let rest: Vec<&str> = words
                    .chain(active_children(statement).flat_map(|child| child.text.split_whitespace()))
                    .collect();
                protocols.push(entry(protocol, &rest));
            }
        }
    }
    protocols
}

pub(super) fn parse_dot1q_tunneling(tunneling: &ConfigLine) -> VlanDot1qTunneling {
    VlanDot1qTunneling {
        customer_vlans: args_of(tunneling, "customer-vlans")
            .into_iter()
            .flat_map(list_values)
            .collect(),
        layer2_protocol_tunneling: parse_layer2_protocol_tunneling(tunneling),
    }
}
