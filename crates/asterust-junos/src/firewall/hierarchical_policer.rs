//! `hierarchical-policer`
//! `firewall { hierarchical-policer <name> { aggregate { ... } premium { ... } } }`.
//!
//! # See also
//!
//! - [hierarchical-policer](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/hierarchical-policer-edit-firewall.html)

use crate::{arg_of, child_block, split_keyword, statements, unquote};
use asterust::config::ConfigLine;

/// The `aggregate` or `premium` limits of a hierarchical policer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct HierarchicalLimit {
    pub bandwidth_limit: Option<String>,
    pub burst_size_limit: Option<String>,
    /// From `if-exceeding-pps`.
    pub pps_limit: Option<String>,
    /// From `if-exceeding-pps`.
    pub packet_burst: Option<String>,
    /// `then discard`.
    pub discard: bool,
    pub forwarding_class: Option<String>,
    pub loss_priority: Option<String>,
}

/// A `hierarchical-policer <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct HierarchicalPolicer {
    pub name: String,
    pub aggregate: Option<HierarchicalLimit>,
    pub premium: Option<HierarchicalLimit>,
}

pub(super) fn parse_hierarchical_policer(name: &str, line: &ConfigLine) -> HierarchicalPolicer {
    HierarchicalPolicer {
        name: name.to_string(),
        aggregate: child_block(line, "aggregate").map(parse_limit),
        premium: child_block(line, "premium").map(parse_limit),
    }
}

fn parse_limit(line: &ConfigLine) -> HierarchicalLimit {
    let exceeding = |block: &str, keyword: &str| {
        child_block(line, block)
            .and_then(|b| arg_of(b, keyword))
            .map(str::to_string)
    };
    let mut limit = HierarchicalLimit {
        bandwidth_limit: exceeding("if-exceeding", "bandwidth-limit"),
        burst_size_limit: exceeding("if-exceeding", "burst-size-limit"),
        pps_limit: exceeding("if-exceeding-pps", "pps-limit"),
        packet_burst: exceeding("if-exceeding-pps", "packet-burst"),
        ..HierarchicalLimit::default()
    };
    for statement in statements(line, "then") {
        let (action, arg) = split_keyword(statement);
        match action {
            "discard" => limit.discard = true,
            "forwarding-class" => limit.forwarding_class = Some(unquote(arg).to_string()),
            "loss-priority" => limit.loss_priority = Some(unquote(arg).to_string()),
            _ => {}
        }
    }
    limit
}
