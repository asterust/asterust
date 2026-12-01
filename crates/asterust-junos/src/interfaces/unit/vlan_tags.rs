//! `vlan-tags`
//! `interfaces { <name> { unit <n> { vlan-tags ...; } } }`.
//!
//! # See also
//!
//! - [vlan-tags (Stacked VLAN Tags)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-tags-edit-interfaces.html)

use crate::{statement_words, value_after};
use asterust::config::ConfigLine;

/// The `vlan-tags` of a dual-tagged unit. Each tag is written `<tpid>.<vlan-id>`, e.g.
/// `"0x8100.100"`, or as a bare VLAN ID.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanTags {
    pub outer: Option<String>,
    pub inner: Option<String>,
    /// From `inner-range <tpid>.<vlan-id>-<vlan-id>`.
    pub inner_range: Option<String>,
    /// From `inner-list [ <vlan-id> ... ]`.
    pub inner_list: Vec<String>,
}

pub(crate) fn parse_vlan_tags(unit: &ConfigLine) -> Option<VlanTags> {
    let words = statement_words(unit, "vlan-tags")?;
    Some(VlanTags {
        outer: value_after(&words, "outer"),
        inner: value_after(&words, "inner"),
        inner_range: value_after(&words, "inner-range"),
        inner_list: inner_list(&words),
    })
}

/// The values after `inner-list`: a bracketed list or a single value.
fn inner_list(words: &[&str]) -> Vec<String> {
    let Some(position) = words.iter().position(|w| *w == "inner-list") else {
        return Vec::new();
    };
    let mut values = Vec::new();
    let mut in_brackets = false;
    for word in &words[position + 1..] {
        match *word {
            "[" => in_brackets = true,
            "]" => break,
            value if in_brackets => values.push(value.to_string()),
            value => {
                values.push(value.to_string());
                break;
            }
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use crate::interfaces::interfaces;
    use asterust::config::juniper;

    // Not from documentation: the `inner-list` of the vlan-tags CLI Reference page. See the README "Sources".
    #[test]
    fn extracts_inner_list() {
        let ifaces = interfaces(&juniper::parse_braces(
            "interfaces {\n    ge-0/0/0 {\n        unit 1 {\n            vlan-tags outer 0x8100.100 inner-list [ 10 20 30 ];\n        }\n        unit 2 {\n            vlan-tags outer 100 inner-list 40;\n        }\n        unit 3 {\n            vlan-tags outer 100 inner 200;\n        }\n    }\n}\n",
        ));
        let units = &ifaces[0].units;
        let list = units[0].vlan_tags.as_ref().unwrap();
        assert_eq!(list.outer.as_deref(), Some("0x8100.100"));
        assert_eq!(list.inner_list, ["10", "20", "30"]);
        assert_eq!(units[1].vlan_tags.as_ref().unwrap().inner_list, ["40"]);
        let plain = units[2].vlan_tags.as_ref().unwrap();
        assert!(plain.inner_list.is_empty());
        assert_eq!(plain.inner.as_deref(), Some("200"));
    }
}
