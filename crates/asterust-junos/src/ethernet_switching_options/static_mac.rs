//! `static`
//! `ethernet-switching-options { static { vlan <name> { mac <address> { next-hop <interface>; } } } }`.
//!
//! The static MAC addresses of a VLAN and the interface each one is reached through.
//!
//! # See also
//!
//! - [mac](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-edit-ethernet-switching-options-static.html)
//! - [next-hop](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/next-hop-edit-ethernet-switching-options-static.html)

use crate::{active_children, child_block, named_children, split_name, value_after};
use asterust::config::ConfigLine;

/// A `mac` of a VLAN of `static`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct StaticMac {
    /// The VLAN name or ID.
    pub vlan: String,
    pub mac_address: String,
    pub next_hop: Option<String>,
}

/// `mac <address> { next-hop <interface>; }` or, on QFX Series switches, `mac <address> next-hop <interface>;`.
pub(super) fn parse_static_macs(options: &ConfigLine) -> Vec<StaticMac> {
    let Some(block) = child_block(options, "static") else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for (vlan, vlan_block) in named_children(block, "vlan") {
        for statement in active_children(vlan_block) {
            let Some(arg) = statement.arg("mac") else { continue };
            let (address, rest) = split_name(arg);
            let words: Vec<&str> = rest
                .split_whitespace()
                .chain(active_children(statement).flat_map(|child| child.text.split_whitespace()))
                .collect();
            entries.push(StaticMac {
                vlan: split_name(vlan).0.to_string(),
                mac_address: address.to_string(),
                next_hop: value_after(&words, "next-hop"),
            });
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_static_macs() {
        let macs = ethernet_switching_options(&juniper::parse_braces(
            r#"
ethernet-switching-options {
    static {
        vlan employee {
            mac 00:11:22:33:44:55 {
                next-hop ge-0/0/3.0;
            }
            mac 00:11:22:33:44:66 next-hop ge-0/0/4.0;
        }
        vlan 100 {
            mac 00:aa:bb:cc:dd:ee;
        }
    }
}
"#,
        ))
        .unwrap()
        .static_macs;
        assert_eq!(macs.len(), 3);
        assert_eq!(
            (macs[0].vlan.as_str(), macs[0].mac_address.as_str()),
            ("employee", "00:11:22:33:44:55")
        );
        assert_eq!(macs[0].next_hop.as_deref(), Some("ge-0/0/3.0"));
        assert_eq!(macs[1].next_hop.as_deref(), Some("ge-0/0/4.0"));
        assert_eq!((macs[2].vlan.as_str(), macs[2].next_hop.as_deref()), ("100", None));
    }
}
