//! `hierarchical-scheduler`
//! `interfaces { <name> { hierarchical-scheduler { ... } } }` and `interfaces { hierarchical-scheduler { ... } }`.
//!
//! # See also
//!
//! - [hierarchical-scheduler (CoS)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/hierarchical-scheduler-edit-cos.html)
//! - [hierarchical-scheduler (Subscriber Interfaces on MX Series Routers)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/hierarchical-schedulers-edit-interfaces.html)

use crate::{statement_words, top_level, value_after};
use asterust::config::{Config, ConfigLine};

/// The `hierarchical-scheduler` statement.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct HierarchicalScheduler {
    pub implicit_hierarchy: bool,
    pub maximum_hierarchy_levels: Option<String>,
}

/// Returns the `hierarchical-scheduler` written directly under the top-level `interfaces` block.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::interfaces::hierarchical_scheduler;
///
/// let config = juniper::parse_braces(
///     "interfaces {\n    hierarchical-scheduler {\n        maximum-hierarchy-levels 2;\n    }\n}\n",
/// );
/// assert_eq!(hierarchical_scheduler(&config).unwrap().maximum_hierarchy_levels.as_deref(), Some("2"));
/// ```
pub fn hierarchical_scheduler(config: &Config) -> Option<HierarchicalScheduler> {
    parse_hierarchical_scheduler(top_level(config, "interfaces")?)
}

pub(super) fn parse_hierarchical_scheduler(interface: &ConfigLine) -> Option<HierarchicalScheduler> {
    let words = statement_words(interface, "hierarchical-scheduler")?;
    Some(HierarchicalScheduler {
        implicit_hierarchy: words.contains(&"implicit-hierarchy"),
        maximum_hierarchy_levels: value_after(&words, "maximum-hierarchy-levels"),
    })
}
