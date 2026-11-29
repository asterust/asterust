//! The configuration shared by `protocols igmp` and `protocols mld`.

use super::traceoptions::{parse_traceoptions, Traceoptions};
use crate::{arg_of, args_of, child_block, has_leaf, list_values, named_children, split_name, toggle};
use asterust::config::ConfigLine;

/// A `source <address>` of a static group.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MembershipStaticSource {
    pub address: String,
    pub source_count: Option<String>,
    pub source_increment: Option<String>,
}

/// A `group <address>` of an interface's `static` statement, which simulates joins without any receiver.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MembershipStaticGroup {
    pub group: String,
    pub exclude: bool,
    pub group_count: Option<String>,
    pub group_increment: Option<String>,
    pub sources: Vec<MembershipStaticSource>,
}

/// An `interface <name>` entry of IGMP or MLD; the name can be `all`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MembershipInterface {
    pub name: String,
    pub disable: bool,
    /// `Some(true)` for `accounting`, `Some(false)` for `no-accounting`.
    pub accounting: Option<bool>,
    pub distributed: bool,
    pub group_limit: Option<String>,
    pub group_policies: Vec<String>,
    pub group_threshold: Option<String>,
    pub immediate_leave: bool,
    pub log_interval: Option<String>,
    /// One map name for IGMP, a list for MLD.
    pub oif_maps: Vec<String>,
    pub passive: bool,
    /// IGMP only.
    pub promiscuous_mode: bool,
    pub ssm_map: Option<String>,
    pub ssm_map_policy: Option<String>,
    pub static_groups: Vec<MembershipStaticGroup>,
    pub version: Option<String>,
}

/// The `protocols igmp` or `protocols mld` configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct GroupMembership {
    pub accounting: bool,
    pub interfaces: Vec<MembershipInterface>,
    /// Packets per second.
    pub maximum_transmit_rate: Option<String>,
    /// Seconds.
    pub query_interval: Option<String>,
    /// Seconds.
    pub query_last_member_interval: Option<String>,
    /// Seconds.
    pub query_response_interval: Option<String>,
    pub robust_count: Option<String>,
    pub traceoptions: Option<Traceoptions>,
}

fn parse_static_groups(interface: &ConfigLine) -> Vec<MembershipStaticGroup> {
    child_block(interface, "static")
        .map(|block| {
            named_children(block, "group")
                .map(|(arg, group)| MembershipStaticGroup {
                    group: split_name(arg).0.to_string(),
                    exclude: has_leaf(group, "exclude"),
                    group_count: arg_of(group, "group-count").map(str::to_string),
                    group_increment: arg_of(group, "group-increment").map(str::to_string),
                    sources: named_children(group, "source")
                        .map(|(arg, source)| MembershipStaticSource {
                            address: split_name(arg).0.to_string(),
                            source_count: arg_of(source, "source-count").map(str::to_string),
                            source_increment: arg_of(source, "source-increment").map(str::to_string),
                        })
                        .collect(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_interface(name: &str, interface: &ConfigLine) -> MembershipInterface {
    let field = |keyword: &str| arg_of(interface, keyword).map(str::to_string);
    let list =
        |keyword: &str| -> Vec<String> { args_of(interface, keyword).into_iter().flat_map(list_values).collect() };
    MembershipInterface {
        name: name.to_string(),
        disable: has_leaf(interface, "disable"),
        accounting: toggle(interface, "accounting"),
        distributed: has_leaf(interface, "distributed"),
        group_limit: field("group-limit"),
        group_policies: list("group-policy"),
        group_threshold: field("group-threshold"),
        immediate_leave: has_leaf(interface, "immediate-leave"),
        log_interval: field("log-interval"),
        oif_maps: list("oif-map"),
        passive: has_leaf(interface, "passive"),
        promiscuous_mode: has_leaf(interface, "promiscuous-mode"),
        ssm_map: field("ssm-map"),
        ssm_map_policy: field("ssm-map-policy"),
        static_groups: parse_static_groups(interface),
        version: field("version"),
    }
}

/// Reads an `igmp` or `mld` block.
pub(super) fn parse_group_membership(block: &ConfigLine) -> GroupMembership {
    let field = |keyword: &str| arg_of(block, keyword).map(str::to_string);
    GroupMembership {
        accounting: has_leaf(block, "accounting"),
        interfaces: named_children(block, "interface")
            .map(|(name, interface)| parse_interface(name, interface))
            .collect(),
        maximum_transmit_rate: field("maximum-transmit-rate"),
        query_interval: field("query-interval"),
        query_last_member_interval: field("query-last-member-interval"),
        query_response_interval: field("query-response-interval"),
        robust_count: field("robust-count"),
        traceoptions: parse_traceoptions(block),
    }
}
