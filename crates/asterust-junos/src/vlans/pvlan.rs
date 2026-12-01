//! `pvlan` and `private-vlan`
//! `vlans { <name> { pvlan { ... } private-vlan (isolated | community) vlan-id <id>; } }`.
//!
//! # See also
//!
//! - [pvlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/private-vlan-qfx-series.html)
//! - [isolation-vlan-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/isolation-id-edit-vlans-qfx-series.html)
//! - [extend-secondary-vlan-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/extend-secondary-vlan-qfx-series.html)
//! - [private-vlan (EX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/private-vlan-bridging-ex-series.html)

use crate::{statement_words, value_after};
use asterust::config::ConfigLine;

/// The `pvlan` statement: the VLAN is a private (primary) VLAN.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanPvlan {
    /// The tag of the interswitch isolated VLAN.
    pub isolation_vlan_id: Option<String>,
    /// Secondary VLAN trunk traffic keeps its secondary VLAN tag when it egresses.
    pub extend_secondary_vlan_id: Option<String>,
}

/// The `private-vlan` statement: the VLAN is a secondary VLAN.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanPrivateVlan {
    /// `isolated` or `community`.
    pub kind: String,
    pub vlan_id: Option<String>,
}

pub(super) fn parse_pvlan(vlan: &ConfigLine) -> Option<VlanPvlan> {
    let words = statement_words(vlan, "pvlan")?;
    Some(VlanPvlan {
        isolation_vlan_id: value_after(&words, "isolation-vlan-id"),
        extend_secondary_vlan_id: value_after(&words, "extend-secondary-vlan-id"),
    })
}

pub(super) fn parse_private_vlan(vlan: &ConfigLine) -> Option<VlanPrivateVlan> {
    let words = statement_words(vlan, "private-vlan")?;
    Some(VlanPrivateVlan {
        kind: words.first()?.to_string(),
        vlan_id: value_after(&words, "vlan-id"),
    })
}
