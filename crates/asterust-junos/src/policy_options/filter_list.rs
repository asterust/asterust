//! `route-filter-list` and `source-address-filter-list`
//! `policy-options { route-filter-list <name> { ... } }`.
//!
//! Both lists hold the same kind of entry, a prefix with a match type, as the `route-filter` and
//! `source-address-filter` conditions of a policy term.
//!
//! # See also
//!
//! - [route-filter-list](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/route-filter-list-edit-policy-options.html)
//! - [source-address-filter-list](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/source-address-filter-list-edit-policy-options.html)

use super::RouteFilter;
use crate::{active_children, split_keyword};
use asterust::config::ConfigLine;

/// A `route-filter-list <name>` or `source-address-filter-list <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RouteFilterList {
    pub name: String,
    /// The entries, each a prefix and its match type and actions, e.g. `"orlonger accept"`.
    pub filters: Vec<RouteFilter>,
}

pub(super) fn parse_filter_list(name: &str, line: &ConfigLine) -> RouteFilterList {
    RouteFilterList {
        name: name.to_string(),
        filters: active_children(line)
            .filter(|c| !c.text.starts_with("apply-groups"))
            .map(|c| {
                let (prefix, match_type) = split_keyword(&c.text);
                RouteFilter {
                    prefix: prefix.to_string(),
                    match_type: Some(match_type).filter(|m| !m.is_empty()).map(str::to_string),
                }
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::policy_options::policy_options;
    use asterust::config::juniper;

    // Adapted from the Routing Policies, Firewall Filters, and Traffic Policers User Guide, Example: Configuring Route
    // Filter Lists: the `set policy-options route-filter-list` commands, written in brace form; see the README
    // "Sources".
    #[test]
    fn reads_the_guide_route_filter_list() {
        let config = juniper::parse_braces(
            "policy-options {\n    route-filter-list rf-list-1 {\n        203.0.113.0/29 exact;\n        203.0.113.8/29 exact;\n        203.0.113.16/29 orlonger accept;\n    }\n}\n",
        );
        let lists = policy_options(&config).unwrap().route_filter_lists;
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].name, "rf-list-1");
        assert_eq!(lists[0].filters.len(), 3);
        assert_eq!(lists[0].filters[0].prefix, "203.0.113.0/29");
        assert_eq!(lists[0].filters[0].match_type.as_deref(), Some("exact"));
        assert_eq!(lists[0].filters[2].match_type.as_deref(), Some("orlonger accept"));
    }

    // Not from documentation: the `source-address-filter-list` definition is written like `route-filter-list`; the CLI
    // Reference page gives only its name.
    #[test]
    fn reads_a_source_address_filter_list() {
        let config = juniper::parse_braces(
            "policy-options {\n    source-address-filter-list SOURCES {\n        10.83.0.0/16 orlonger;\n        10.84.0.0/16;\n    }\n}\n",
        );
        let lists = policy_options(&config).unwrap().source_address_filter_lists;
        assert_eq!(lists[0].name, "SOURCES");
        assert_eq!(lists[0].filters[0].match_type.as_deref(), Some("orlonger"));
        assert_eq!(lists[0].filters[1].prefix, "10.84.0.0/16");
        assert_eq!(lists[0].filters[1].match_type, None);
    }
}
