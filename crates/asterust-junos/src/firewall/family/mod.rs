//! `family`
//! `firewall { family <family> { ... } }`.
//!
//! # See also
//!
//! - [family (Firewall)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/family-edit-firewall.html)

mod filter;

pub use filter::{FilterAction, FilterActions, FilterKind, FilterTerm, FirewallFilter, MatchCondition};

use crate::named_children;
use asterust::config::ConfigLine;
use filter::parse_filter;

/// The filters under each `family`, and those written directly under `firewall`, which are `family inet`.
pub(super) fn filters(firewall: &ConfigLine) -> Vec<FirewallFilter> {
    let kinds = [
        ("filter", FilterKind::Filter),
        ("simple-filter", FilterKind::SimpleFilter),
        ("service-filter", FilterKind::ServiceFilter),
    ];
    let mut found: Vec<FirewallFilter> = named_children(firewall, "filter")
        .map(|(name, filter)| parse_filter("inet", FilterKind::Filter, name, filter))
        .collect();
    for (family, family_line) in named_children(firewall, "family") {
        for (keyword, kind) in kinds {
            found.extend(
                named_children(family_line, keyword).map(|(name, filter)| parse_filter(family, kind, name, filter)),
            );
        }
    }
    found
}
