//! `redundant-trunk-group`
//! `redundant-trunk-group { group <name> { ... } }` in `ethernet-switching-options` and `switch-options`.
//!
//! The primary and secondary link of a trunk, which the secondary takes over from the primary without waiting for
//! spanning-tree convergence.
//!
//! # See also
//!
//! - [redundant-trunk-group](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/redundant-trunk-group-cfm.html)
//! - [group](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/group-edit-redundant-trunk-group.html)
//! - [interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-cfm.html)
//! - [preempt-cutover-timer](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/preempt-cutover-timer-edit-redundant-trunk-group.html)
//! - [Redundant Trunk Groups](https://networkingdocs.hpe.com/documentation/us/en/software/junos/multicast-l2/topics/topic-map/redundant-trunk-groups.html), for the examples behind the test

use crate::{arg_of, child_block, has_leaf, named_children, split_name};
use asterust::config::ConfigLine;

/// An `interface` of a redundant trunk group.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RedundantTrunkLink {
    pub name: String,
    /// The primary link takes over whenever it can; without one the link with the higher port number is active.
    pub primary: bool,
}

/// A `group <name>` of `redundant-trunk-group`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RedundantTrunkGroup {
    pub name: String,
    pub interfaces: Vec<RedundantTrunkLink>,
    /// Seconds a re-enabled primary link waits before taking over again; 1 by default.
    pub preempt_cutover_timer: Option<String>,
}

/// Reads the `redundant-trunk-group` block of `options`.
pub(crate) fn parse_redundant_trunk_groups(options: &ConfigLine) -> Vec<RedundantTrunkGroup> {
    let Some(block) = child_block(options, "redundant-trunk-group") else {
        return Vec::new();
    };
    named_children(block, "group")
        .map(|(name, group)| RedundantTrunkGroup {
            name: split_name(name).0.to_string(),
            interfaces: named_children(group, "interface")
                .map(|(arg, link)| {
                    let (name, rest) = split_name(arg);
                    RedundantTrunkLink {
                        name: name.to_string(),
                        primary: rest.split_whitespace().any(|word| word == "primary") || has_leaf(link, "primary"),
                    }
                })
                .collect(),
            preempt_cutover_timer: arg_of(group, "preempt-cutover-timer").map(str::to_string),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use crate::switch_options::switch_options;
    use asterust::config::juniper;

    const GROUP: &str = r#"
    redundant-trunk-group {
        group rtg0 {
            preempt-cutover-timer 60;
            interface ge-0/0/9.0 {
                primary;
            }
            interface ge-0/0/10.0;
        }
    }
"#;

    // Adapted from the Ethernet Switching User Guide, Redundant Trunk Groups: the results of the examples for devices
    // with and without ELS support (the group is called `example1` there); see the README "Sources".
    #[test]
    fn reads_the_guide_redundant_trunk_group() {
        let els = switch_options(&juniper::parse_braces(&format!("switch-options {{{GROUP}}}\n")))
            .unwrap()
            .redundant_trunk_groups;
        let non_els = ethernet_switching_options(&juniper::parse_braces(&format!(
            "ethernet-switching-options {{{GROUP}}}\n"
        )))
        .unwrap()
        .redundant_trunk_groups;
        assert_eq!(els, non_els);
        let group = &els[0];
        assert_eq!(group.name, "rtg0");
        assert_eq!(group.preempt_cutover_timer.as_deref(), Some("60"));
        assert_eq!(group.interfaces.len(), 2);
        assert_eq!(group.interfaces[0].name, "ge-0/0/9.0");
        assert!(group.interfaces[0].primary);
        assert_eq!(group.interfaces[1].name, "ge-0/0/10.0");
        assert!(!group.interfaces[1].primary);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_line_forms() {
        let groups = switch_options(&juniper::parse_braces(
            "switch-options {\n    redundant-trunk-group {\n        group a {\n            interface ge-0/0/1.0 primary;\n            interface ge-0/0/2.0;\n        }\n        group b {\n            interface ae0.0;\n            interface ae1.0;\n        }\n    }\n}\n",
        ))
        .unwrap()
        .redundant_trunk_groups;
        assert_eq!(groups.len(), 2);
        assert!(groups[0].interfaces[0].primary && !groups[0].interfaces[1].primary);
        assert!(groups[1].interfaces.iter().all(|link| !link.primary));
        assert!(groups[1].preempt_cutover_timer.is_none());
    }
}
