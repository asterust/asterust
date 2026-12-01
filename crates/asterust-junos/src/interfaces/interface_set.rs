//! `interface-set`
//! `interfaces { interface-set <name> { interface <name> { ... } } }`.
//!
//! # See also
//!
//! - [interface-set (Ethernet Interfaces)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-set-edit-interfaces-ethernet.html)
//! - [interface-set (IP Demux Interfaces)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-set-edit-interfaces-ip-demux.html)

use crate::{active_children, top_level, value_after};
use asterust::config::{Config, ConfigLine};

/// An `interface` of an interface set.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InterfaceSetMember {
    pub name: String,
    pub unit: Option<String>,
    pub vlan_tags_outer: Option<String>,
}

/// An `interface-set`: a group of logical interfaces, for example to attach a scheduler.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InterfaceSet {
    pub name: String,
    pub interfaces: Vec<InterfaceSetMember>,
}

fn parse_member(member: &ConfigLine) -> Option<InterfaceSetMember> {
    // Written `interface <name> { unit <n>; }` or `interface <name> unit <n>;`.
    let words: Vec<&str> = member
        .text
        .split_whitespace()
        .skip(1)
        .chain(active_children(member).flat_map(|c| c.text.split_whitespace()))
        .collect();
    Some(InterfaceSetMember {
        name: words.first()?.to_string(),
        unit: value_after(&words, "unit"),
        vlan_tags_outer: value_after(&words, "vlan-tags-outer"),
    })
}

/// Returns every `interface-set` under the top-level `interfaces` block.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::interfaces::interface_sets;
///
/// let config = juniper::parse_braces(
///     "interfaces {\n    interface-set subs {\n        interface ge-0/0/1 {\n            unit 100;\n        }\n    }\n}\n",
/// );
/// let sets = interface_sets(&config);
/// assert_eq!(sets[0].name, "subs");
/// assert_eq!(sets[0].interfaces[0].unit.as_deref(), Some("100"));
/// ```
pub fn interface_sets(config: &Config) -> Vec<InterfaceSet> {
    let Some(root) = top_level(config, "interfaces") else {
        return Vec::new();
    };
    active_children(root)
        .filter_map(|set| {
            let name = set.arg("interface-set")?.trim().to_string();
            let interfaces = active_children(set)
                .filter(|c| c.arg("interface").is_some())
                .filter_map(parse_member)
                .collect();
            Some(InterfaceSet { name, interfaces })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::interface_sets;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn extracts_interface_sets() {
        let sets = interface_sets(&juniper::parse_braces(
            r#"
interfaces {
    interface-set subscribers {
        interface ge-0/0/1 {
            unit 100;
        }
        interface ge-0/0/2 {
            vlan-tags-outer 200;
        }
        interface ge-0/0/3 unit 7;
    }
    interface-set empty;
}
"#,
        ));
        assert_eq!(sets.len(), 2);
        let members = &sets[0].interfaces;
        assert_eq!(sets[0].name, "subscribers");
        assert_eq!(members.len(), 3);
        assert_eq!(members[0].name, "ge-0/0/1");
        assert_eq!(members[0].unit.as_deref(), Some("100"));
        assert_eq!(members[1].vlan_tags_outer.as_deref(), Some("200"));
        assert_eq!(members[1].unit, None);
        assert_eq!(members[2].unit.as_deref(), Some("7"));
        assert_eq!(sets[1].name, "empty");
        assert!(sets[1].interfaces.is_empty());
    }
}
