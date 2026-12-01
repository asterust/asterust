//! `rpf-selection`
//! `protocols { pim { rpf-selection { ... } } }`.
//!
//! # See also
//!
//! - [rpf-selection](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rpf-selection-edit-protocols-pim.html)
//! - [group (PIM RPF selection)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/group-edit-routing-instances-protocols-pim.html)
//! - [prefix-list (PIM RPF selection)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/prefix-list-edit-routing-instances-protocols-pim.html)
//! - [source (PIM RPF selection)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/source-edit-routing-instances-protocols-pim.html)
//! - [wildcard-source](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/wildcard-source-edit-routing-instances-protocols-pim.html)
//! - [next-hop (PIM RPF selection)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/next-hop-edit-routing-instances-protocols-pim.html)

use crate::{arg_of, child_block, named_children};
use asterust::config::ConfigLine;

/// A `source <address> { next-hop <address>; }` of an RPF selection entry.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimRpfSource {
    pub address: String,
    pub next_hop: Option<String>,
}

/// A `group <address>` or `prefix-list <name>` of `rpf-selection`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimRpfSelectionEntry {
    /// The group address or the prefix list name.
    pub name: String,
    pub sources: Vec<PimRpfSource>,
    /// `wildcard-source { next-hop ...; }`.
    pub wildcard_source_next_hop: Option<String>,
}

/// The `rpf-selection` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimRpfSelection {
    pub groups: Vec<PimRpfSelectionEntry>,
    pub prefix_lists: Vec<PimRpfSelectionEntry>,
}

fn parse_entry(name: &str, entry: &ConfigLine) -> PimRpfSelectionEntry {
    PimRpfSelectionEntry {
        name: name.to_string(),
        sources: named_children(entry, "source")
            .map(|(address, source)| PimRpfSource {
                address: address.to_string(),
                next_hop: arg_of(source, "next-hop").map(str::to_string),
            })
            .collect(),
        wildcard_source_next_hop: child_block(entry, "wildcard-source")
            .and_then(|wildcard| arg_of(wildcard, "next-hop"))
            .map(str::to_string),
    }
}

pub(super) fn parse_rpf_selection(selection: &ConfigLine) -> PimRpfSelection {
    PimRpfSelection {
        groups: named_children(selection, "group")
            .map(|(name, entry)| parse_entry(name, entry))
            .collect(),
        prefix_lists: named_children(selection, "prefix-list")
            .map(|(name, entry)| parse_entry(name, entry))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::protocols::pim::pim;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_groups_and_prefix_lists() {
        let pim = pim(&juniper::parse_braces(
            r#"
protocols {
    pim {
        rpf-selection {
            group 225.1.1.1 {
                source 10.0.0.1 {
                    next-hop 192.168.1.1;
                }
                source 10.0.0.2 {
                    next-hop 192.168.1.2;
                }
                wildcard-source {
                    next-hop 192.168.1.3;
                }
            }
            group 225.2.2.2 {
                wildcard-source {
                    next-hop 192.168.2.1;
                }
            }
            prefix-list rpf-list {
                source 10.1.0.0/16 {
                    next-hop 192.168.3.1;
                }
            }
        }
    }
}
"#,
        ))
        .unwrap();
        let selection = pim.rpf_selection.unwrap();
        assert_eq!(selection.groups.len(), 2);
        let first = &selection.groups[0];
        assert_eq!(first.name, "225.1.1.1");
        assert_eq!(first.sources.len(), 2);
        assert_eq!(first.sources[0].address, "10.0.0.1");
        assert_eq!(first.sources[0].next_hop.as_deref(), Some("192.168.1.1"));
        assert_eq!(first.sources[1].next_hop.as_deref(), Some("192.168.1.2"));
        assert_eq!(first.wildcard_source_next_hop.as_deref(), Some("192.168.1.3"));
        let second = &selection.groups[1];
        assert!(second.sources.is_empty());
        assert_eq!(second.wildcard_source_next_hop.as_deref(), Some("192.168.2.1"));
        let list = &selection.prefix_lists[0];
        assert_eq!(list.name, "rpf-list");
        assert_eq!(list.sources[0].address, "10.1.0.0/16");
        assert_eq!(list.sources[0].next_hop.as_deref(), Some("192.168.3.1"));
        assert_eq!(list.wildcard_source_next_hop, None);
    }

    #[test]
    fn rpf_selection_is_optional() {
        let pim = pim(&juniper::parse_braces(
            "protocols {\n    pim {\n        interface all;\n    }\n}\n",
        ))
        .unwrap();
        assert!(pim.rpf_selection.is_none());
    }
}
