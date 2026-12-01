//! `hierarchical-scheduler`
//! `interfaces { <name> { hierarchical-scheduler { ... } } }`.
//!
//! # See also
//!
//! - [hierarchical-scheduler (Subscriber Interfaces on MX Series Routers)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/hierarchical-schedulers-edit-interfaces.html)

use crate::{statement_words, value_after};
use asterust::config::ConfigLine;

/// The `hierarchical-scheduler` statement.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct HierarchicalScheduler {
    pub implicit_hierarchy: bool,
    pub maximum_hierarchy_levels: Option<String>,
}

pub(super) fn parse_hierarchical_scheduler(interface: &ConfigLine) -> Option<HierarchicalScheduler> {
    let words = statement_words(interface, "hierarchical-scheduler")?;
    Some(HierarchicalScheduler {
        implicit_hierarchy: words.contains(&"implicit-hierarchy"),
        maximum_hierarchy_levels: value_after(&words, "maximum-hierarchy-levels"),
    })
}
