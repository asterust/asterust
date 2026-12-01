//! `bgp`
//! `services { rpm { bgp { ... } } }`.
//!
//! The probes that RPM sends to BGP neighbors it discovers.
//!
//! # See also
//!
//! - [rpm (Services)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rpm-bgp-edit-services.html)
//! - [bgp (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bgp-edit-services.html)
//! - [logical-system (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/logical-system-edit-services.html)
//! - [routing-instances (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/routing-instances-edit-services.html)
//! - [Examples: Configuring BGP Neighbor Discovery on SRX Series Firewalls and MX, M, T and PTX Series Routers With RPM](https://networkingdocs.hpe.com/documentation/us/en/software/junos/flow-monitoring/topics/example/bgp-neighbor-discovery-through-rpm-configuring.html), for the examples behind the test

use crate::{active_children, arg_of, first_word, list_values, split_name};
use asterust::config::ConfigLine;

/// A logical system of `bgp`, with the routing instances to probe in it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmBgpLogicalSystem {
    /// `null` is the default logical system.
    pub name: String,
    pub routing_instances: Vec<String>,
}

/// The `services rpm bgp` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmBgp {
    pub data_fill: Option<String>,
    pub data_size: Option<String>,
    pub destination_port: Option<String>,
    pub history_size: Option<String>,
    pub moving_average_size: Option<String>,
    pub probe_count: Option<String>,
    pub probe_interval: Option<String>,
    pub probe_type: Option<String>,
    pub test_interval: Option<String>,
    pub ttl: Option<String>,
    pub logical_systems: Vec<RpmBgpLogicalSystem>,
    /// From `routing-instances` (CLI Reference) or `routing-instance` (guide): the instances to probe, `default` for the
    /// default one.
    pub routing_instances: Vec<String>,
}

/// The names of `<keyword> <name>;`, `<keyword> [ <name> ... ];` and `<keyword> { <name>; ... }`.
fn names(parent: &ConfigLine, keyword: &str) -> Vec<String> {
    let mut names = Vec::new();
    for statement in active_children(parent).filter(|c| c.text == keyword || c.arg(keyword).is_some()) {
        if let Some(arg) = statement.arg(keyword) {
            names.extend(list_values(arg));
        }
        names.extend(
            active_children(statement)
                .filter_map(|c| first_word(&c.text))
                .map(str::to_string),
        );
    }
    names
}

fn parse_logical_systems(bgp: &ConfigLine) -> Vec<RpmBgpLogicalSystem> {
    let mut systems = Vec::new();
    for statement in active_children(bgp).filter(|c| c.text == "logical-system" || c.arg("logical-system").is_some()) {
        if let Some(arg) = statement.arg("logical-system") {
            // `logical-system <name> { routing-instances <name>; }` or `logical-system <name> routing-instances <name>;`.
            let (name, rest) = split_name(arg);
            let mut instances = rest
                .strip_prefix("routing-instances")
                .map(list_values)
                .unwrap_or_default();
            instances.extend(names(statement, "routing-instances"));
            systems.push(RpmBgpLogicalSystem {
                name: name.to_string(),
                routing_instances: instances,
            });
        } else {
            // `logical-system { <name> { routing-instances { <name>; } } <name>; }`.
            systems.extend(active_children(statement).filter_map(|system| {
                Some(RpmBgpLogicalSystem {
                    name: first_word(&system.text)?.to_string(),
                    routing_instances: names(system, "routing-instances"),
                })
            }));
        }
    }
    systems
}

pub(super) fn parse_bgp(bgp: &ConfigLine) -> RpmBgp {
    let field = |keyword: &str| arg_of(bgp, keyword).map(str::to_string);
    let mut routing_instances = names(bgp, "routing-instances");
    routing_instances.extend(names(bgp, "routing-instance"));
    RpmBgp {
        data_fill: field("data-fill"),
        data_size: field("data-size"),
        destination_port: field("destination-port"),
        history_size: field("history-size"),
        moving_average_size: field("moving-average-size"),
        probe_count: field("probe-count"),
        probe_interval: field("probe-interval"),
        probe_type: field("probe-type"),
        test_interval: field("test-interval"),
        ttl: field("ttl"),
        logical_systems: parse_logical_systems(bgp),
        routing_instances,
    }
}

#[cfg(test)]
mod tests {
    use crate::services::services;
    use asterust::config::juniper;

    fn bgp(body: &str) -> super::RpmBgp {
        let text = format!("services {{\n    rpm {{\n        bgp {{\n{body}\n        }}\n    }}\n}}\n");
        services(&juniper::parse_braces(&text))
            .unwrap()
            .rpm
            .unwrap()
            .bgp
            .unwrap()
    }

    // Adapted from the Monitoring, Sampling, and Collection Services Interfaces User Guide, Examples: Configuring BGP
    // Neighbor Discovery on SRX Series Firewalls and MX, M, T and PTX Series Routers With RPM (the three `bgp` blocks);
    // see the README "Sources".
    #[test]
    fn reads_the_guide_bgp_blocks() {
        let all = bgp("probe-type icmp-ping;\nprobe-count 5;\nprobe-interval 1;\ntest-interval 60;\nhistory-size 10;\ndata-size 255;\ndata-fill 0123456789;");
        assert_eq!(all.probe_type.as_deref(), Some("icmp-ping"));
        assert_eq!(all.probe_count.as_deref(), Some("5"));
        assert_eq!(all.probe_interval.as_deref(), Some("1"));
        assert_eq!(all.test_interval.as_deref(), Some("60"));
        assert_eq!(all.history_size.as_deref(), Some("10"));
        assert_eq!(all.data_size.as_deref(), Some("255"));
        assert_eq!(all.data_fill.as_deref(), Some("0123456789"));
        assert!(all.logical_systems.is_empty() && all.routing_instances.is_empty());

        let some = bgp(
            "probe-type icmp-ping;\nlogical-system {\nLS1 {\nrouting-instances {\nRI1;\nRI2;\n}\n}\nLS2;\n}\nrouting-instance {\nRI3;\n}",
        );
        assert_eq!(some.logical_systems.len(), 2);
        assert_eq!(some.logical_systems[0].name, "LS1");
        assert_eq!(some.logical_systems[0].routing_instances, ["RI1", "RI2"]);
        assert_eq!(some.logical_systems[1].name, "LS2");
        assert!(some.logical_systems[1].routing_instances.is_empty());
        assert_eq!(some.routing_instances, ["RI3"]);

        let default = bgp("logical-system {\nnull {\nrouting-instances {\ndefault;\n}\n}\n}");
        assert_eq!(default.logical_systems[0].name, "null");
        assert_eq!(default.logical_systems[0].routing_instances, ["default"]);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_cli_reference_forms() {
        let bgp = bgp(
            "destination-port 49160;\nmoving-average-size 20;\nttl 5;\nrouting-instances VRF-A;\nlogical-system LS1 {\nrouting-instances VRF-B;\n}\nlogical-system LS2 routing-instances [ VRF-C VRF-D ];",
        );
        assert_eq!(bgp.destination_port.as_deref(), Some("49160"));
        assert_eq!(bgp.moving_average_size.as_deref(), Some("20"));
        assert_eq!(bgp.ttl.as_deref(), Some("5"));
        assert_eq!(bgp.routing_instances, ["VRF-A"]);
        assert_eq!(bgp.logical_systems[0].name, "LS1");
        assert_eq!(bgp.logical_systems[0].routing_instances, ["VRF-B"]);
        assert_eq!(bgp.logical_systems[1].name, "LS2");
        assert_eq!(bgp.logical_systems[1].routing_instances, ["VRF-C", "VRF-D"]);
    }
}
