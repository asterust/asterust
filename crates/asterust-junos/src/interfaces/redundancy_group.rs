//! `redundancy-group`
//! `interfaces { <name> { redundancy-group { member-interface <name> { ... } } } }`.
//!
//! The redundant logical tunnel (RLT) bundle used by pseudowire headend termination.
//!
//! # See also
//!
//! - [redundancy-group (Redundant Tunnel)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/redundancy-group-edit-interfaces-tunnel.html)

use crate::{arg_of, has_leaf, named_children};
use asterust::config::ConfigLine;

/// A `member-interface` of a redundant tunnel group.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RedundancyGroupMember {
    pub name: String,
    /// `active` or `backup`.
    pub role: Option<String>,
    pub minimum_links: Option<String>,
}

/// The `redundancy-group` of a redundant tunnel interface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RedundancyGroup {
    pub member_interfaces: Vec<RedundancyGroupMember>,
}

pub(super) fn parse_redundancy_group(group: &ConfigLine) -> RedundancyGroup {
    RedundancyGroup {
        member_interfaces: named_children(group, "member-interface")
            .map(|(name, member)| RedundancyGroupMember {
                name: name.to_string(),
                role: ["active", "backup"]
                    .into_iter()
                    .find(|role| has_leaf(member, role))
                    .map(str::to_string),
                minimum_links: arg_of(member, "minimum-links").map(str::to_string),
            })
            .collect(),
    }
}
