//! `interface`
//! `vlans { <name> { interface <interface>; } }`.
//!
//! # See also
//!
//! - [interface (Logical Interfaces)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-edit-bridge-domains.html)
//! - [pvlan-trunk](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/pvlan-trunk-edit-vlans-ex-series.html)
//! - [ingress (VLANs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ingress-edit-vlans.html)
//! - [isolated](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/isolated-vlan-qfx-series.html)
//! - [promiscuous](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/promiscuous-vlan-qfx-series.html)

use crate::{active_children, first_word, split_name};
use asterust::config::ConfigLine;

/// A member interface of a VLAN, e.g. `xe-0/0/1.0`, with its private VLAN role.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanInterface {
    pub name: String,
    /// `pvlan-trunk`: the trunk port that connects switches sharing a private VLAN.
    pub pvlan_trunk: bool,
    /// `ingress`: the interface only allows ingress traffic.
    pub ingress: bool,
    /// `isolated`: an isolated port of a private VLAN, or a secondary VLAN trunk port.
    pub isolated: bool,
    /// `promiscuous`: a promiscuous access or trunk port of a private VLAN.
    pub promiscuous: bool,
}

fn add(entries: &mut Vec<VlanInterface>, name: &str, words: &[&str]) {
    let position = entries.iter().position(|entry| entry.name == name).unwrap_or_else(|| {
        entries.push(VlanInterface {
            name: name.to_string(),
            pvlan_trunk: false,
            ingress: false,
            isolated: false,
            promiscuous: false,
        });
        entries.len() - 1
    });
    let entry = &mut entries[position];
    entry.pvlan_trunk |= words.contains(&"pvlan-trunk");
    entry.ingress |= words.contains(&"ingress");
    entry.isolated |= words.contains(&"isolated");
    entry.promiscuous |= words.contains(&"promiscuous");
}

fn words<'a>(rest: &'a str, line: &'a ConfigLine) -> Vec<&'a str> {
    rest.split_whitespace()
        .chain(active_children(line).flat_map(|child| child.text.split_whitespace()))
        .collect()
}

/// The `interface` and `interfaces` statements of `parent`, in the one-line form (`interface <name> [<role>];`), the
/// block per interface (`interface <name> { ... }`) and the block of names (`interface { <name>; <name> { ... } }`).
pub(super) fn collect_interfaces(parent: &ConfigLine, entries: &mut Vec<VlanInterface>) {
    for statement in active_children(parent).filter(|c| {
        matches!(c.text.as_str(), "interface" | "interfaces")
            || c.arg("interface").is_some()
            || c.arg("interfaces").is_some()
    }) {
        match statement.arg("interface").or_else(|| statement.arg("interfaces")) {
            Some(arg) => {
                let (name, rest) = split_name(arg);
                add(entries, name, &words(rest, statement));
            }
            None => {
                for member in active_children(statement) {
                    if let Some(name) = first_word(&member.text) {
                        let (_, rest) = split_name(&member.text);
                        add(entries, name, &words(rest, member));
                    }
                }
            }
        }
    }
}
