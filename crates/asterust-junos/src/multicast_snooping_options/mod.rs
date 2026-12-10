//! `multicast-snooping-options`
//! `multicast-snooping-options { ... }`, also inside a routing instance.
//!
//! The global and per-instance options of multicast snooping: flood groups, the forwarding cache thresholds, graceful
//! restart, the STP topology change handling, MC-LAG state replication, bulk next hop updates, OISM and the host
//! outbound traffic class. The same statement in a bridge domain is not extracted, since there is no module for
//! `bridge-domains`.
//!
//! # See also
//!
//! - [`[edit multicast-snooping-options]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-multicast-snooping-options.html)
//! - [multicast-snooping-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/multicast-snooping-options-edit-bridge-domains.html)
//! - [flood-groups](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/flood-groups-edit-bridge-domains.html)
//! - [forwarding-cache](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/forwarding-cache-edit-bridge-domains.html)
//! - [threshold](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/threshold-edit-bridge-domains.html)
//! - [graceful-restart](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/graceful-restart-edit-multicast-snooping.html)
//! - [disable](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/disable-edit-multicast-snooping.html)
//! - [restart-duration](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/restart-duration-edit-multicast-snooping.html)
//! - [ignore-stp-topology-change](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ignore-stp-topology-change-edit-bridge-domains.html)
//! - [multichassis-lag-replicate-state](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/multichassis-replicate-lag-state-edit-multicast-snooping-options.html)
//! - [nexthop-hold-time](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/nexthop-hold-time-edit-multicast-snooping-options.html)
//! - [oism](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/oism-multicast-snooping-options.html)
//! - [host-outbound-traffic](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/host-outbound-traffic-edit-multicast-snooping.html)
//! - [traceoptions](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/traceoptions-multicast-snooping.html)
//! - [Example: Configuring Multicast Snooping](https://networkingdocs.hpe.com/documentation/us/en/software/junos/multicast/topics/topic-map/mcast-snooping.html), for the examples behind the tests

use crate::protocols::traceoptions::{parse_traceoptions, Traceoptions};
use crate::{active_children, arg_of, child_block, has_leaf, list_values, statement_words, top_level, value_after};
use asterust::config::{Config, ConfigLine};

/// The `threshold` of `forwarding-cache`: the number of forwarding cache entries that suspends and resumes snooping.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ForwardingCacheThreshold {
    /// 1 through 200000: no new entries are created at this number.
    pub suppress: Option<String>,
    /// Below the suppress value: new entries are created again below this number.
    pub reuse: Option<String>,
}

/// The `graceful-restart` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MulticastSnoopingGracefulRestart {
    pub disable: bool,
    /// 0 through 300 seconds; 180 by default.
    pub restart_duration: Option<String>,
}

/// The `host-outbound-traffic` statement: the class of the packets the router generates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MulticastSnoopingHostOutboundTraffic {
    pub forwarding_class: Option<String>,
    /// The 802.1p priority, 0 through 7.
    pub dot1p: Option<String>,
}

/// The `oism` statement of optimized intersubnet multicast.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MulticastSnoopingOism {
    pub conserve_mcast_routes_in_pfe: bool,
    pub install_star_g_routes: bool,
}

/// The `multicast-snooping-options` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MulticastSnoopingOptions {
    /// The multicast groups whose traffic is flooded.
    pub flood_groups: Vec<String>,
    pub forwarding_cache: Option<ForwardingCacheThreshold>,
    pub graceful_restart: Option<MulticastSnoopingGracefulRestart>,
    pub host_outbound_traffic: Option<MulticastSnoopingHostOutboundTraffic>,
    /// Ignore the topology change messages of spanning-tree protocols (virtual switches).
    pub ignore_stp_topology_change: bool,
    pub multichassis_lag_replicate_state: bool,
    /// 1 through 1000 milliseconds, in a routing instance of type `virtual-switch` or `vpls`.
    pub nexthop_hold_time: Option<String>,
    pub oism: Option<MulticastSnoopingOism>,
    pub traceoptions: Option<Traceoptions>,
}

fn parse_graceful_restart(options: &ConfigLine) -> Option<MulticastSnoopingGracefulRestart> {
    let words = statement_words(options, "graceful-restart")?;
    Some(MulticastSnoopingGracefulRestart {
        disable: words.contains(&"disable"),
        restart_duration: value_after(&words, "restart-duration").or_else(|| {
            words
                .first()
                .filter(|word| word.parse::<u32>().is_ok())
                .map(|word| word.to_string())
        }),
    })
}

fn parse_forwarding_cache(options: &ConfigLine) -> Option<ForwardingCacheThreshold> {
    let cache = child_block(options, "forwarding-cache")?;
    let words = statement_words(cache, "threshold").unwrap_or_default();
    Some(ForwardingCacheThreshold {
        suppress: value_after(&words, "suppress"),
        reuse: value_after(&words, "reuse"),
    })
}

fn flood_groups(options: &ConfigLine) -> Vec<String> {
    let mut groups = Vec::new();
    for child in active_children(options) {
        let own = if child.text == "flood-groups" {
            Some("")
        } else {
            child.arg("flood-groups")
        };
        let Some(own) = own else { continue };
        let words: Vec<&str> = std::iter::once(own)
            .chain(active_children(child).map(|grandchild| grandchild.text.as_str()))
            .collect();
        groups.extend(list_values(&words.join(" ")));
    }
    groups
}

/// Reads a `multicast-snooping-options` block, from the top level or from a routing instance.
pub(crate) fn parse_multicast_snooping_options(options: &ConfigLine) -> MulticastSnoopingOptions {
    MulticastSnoopingOptions {
        flood_groups: flood_groups(options),
        forwarding_cache: parse_forwarding_cache(options),
        graceful_restart: parse_graceful_restart(options),
        host_outbound_traffic: child_block(options, "host-outbound-traffic").map(|block| {
            MulticastSnoopingHostOutboundTraffic {
                forwarding_class: arg_of(block, "forwarding-class").map(str::to_string),
                dot1p: arg_of(block, "dot1p").map(str::to_string),
            }
        }),
        ignore_stp_topology_change: has_leaf(options, "ignore-stp-topology-change"),
        multichassis_lag_replicate_state: has_leaf(options, "multichassis-lag-replicate-state"),
        nexthop_hold_time: arg_of(options, "nexthop-hold-time").map(str::to_string),
        oism: child_block(options, "oism").map(|block| MulticastSnoopingOism {
            conserve_mcast_routes_in_pfe: has_leaf(block, "conserve-mcast-routes-in-pfe"),
            install_star_g_routes: has_leaf(block, "install-star-g-routes"),
        }),
        traceoptions: parse_traceoptions(options),
    }
}

/// Returns the top-level `multicast-snooping-options` block, or `None` if there is none.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::multicast_snooping_options::multicast_snooping_options;
///
/// let config = juniper::parse_braces("multicast-snooping-options {\n    multichassis-lag-replicate-state;\n}\n");
/// assert!(multicast_snooping_options(&config).unwrap().multichassis_lag_replicate_state);
/// ```
pub fn multicast_snooping_options(config: &Config) -> Option<MulticastSnoopingOptions> {
    top_level(config, "multicast-snooping-options").map(parse_multicast_snooping_options)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routing_instances::routing_instances;
    use asterust::config::juniper;

    fn options(body: &str) -> MulticastSnoopingOptions {
        multicast_snooping_options(&juniper::parse_braces(&format!(
            "multicast-snooping-options {{\n{body}\n}}\n"
        )))
        .unwrap()
    }

    // Adapted from the Multicast Protocols User Guide, Example: Configuring Multicast Snooping: the
    // `multichassis-lag-replicate-state` of the MC-LAG procedure, the forwarding cache and the `flood-groups` and
    // `ignore-stp-topology-change` results of the example, and the bulk update procedure; see the README "Sources".
    #[test]
    fn reads_the_guide_examples() {
        assert!(options("    multichassis-lag-replicate-state;").multichassis_lag_replicate_state);
        let cache = options("    forwarding-cache {\n        threshold {\n            suppress 100;\n            reuse 50;\n        }\n    }");
        let threshold = cache.forwarding_cache.unwrap();
        assert_eq!(
            (threshold.suppress.as_deref(), threshold.reuse.as_deref()),
            (Some("100"), Some("50"))
        );
        let flooding = options("    flood-groups 224.0.0.5;\n    ignore-stp-topology-change;");
        assert_eq!(flooding.flood_groups, ["224.0.0.5"]);
        assert!(flooding.ignore_stp_topology_change && !flooding.multichassis_lag_replicate_state);

        let instances = routing_instances(&juniper::parse_braces(
            "routing-instances {\n    vs {\n        instance-type virtual-switch;\n        multicast-snooping-options {\n            nexthop-hold-time 20;\n        }\n    }\n    plain {\n        instance-type vrf;\n    }\n}\n",
        ));
        let bulk = instances[0].multicast_snooping_options.as_ref().unwrap();
        assert_eq!(bulk.nexthop_hold_time.as_deref(), Some("20"));
        assert!(instances[1].multicast_snooping_options.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_other_statements() {
        let options = options(
            r#"
    flood-groups [ 224.0.0.5 224.0.0.6 ];
    graceful-restart {
        restart-duration 120;
    }
    host-outbound-traffic {
        forwarding-class expedited-forwarding;
        dot1p 5;
    }
    oism {
        install-star-g-routes;
    }
    traceoptions {
        file multicast-snooping-log size 1m;
        flag general;
    }
"#,
        );
        assert_eq!(options.flood_groups, ["224.0.0.5", "224.0.0.6"]);
        let restart = options.graceful_restart.unwrap();
        assert!(!restart.disable);
        assert_eq!(restart.restart_duration.as_deref(), Some("120"));
        let host = options.host_outbound_traffic.unwrap();
        assert_eq!(
            (host.forwarding_class.as_deref(), host.dot1p.as_deref()),
            (Some("expedited-forwarding"), Some("5"))
        );
        let oism = options.oism.unwrap();
        assert!(oism.install_star_g_routes && !oism.conserve_mcast_routes_in_pfe);
        assert_eq!(options.traceoptions.unwrap().flags[0].name, "general");
        assert!(options.forwarding_cache.is_none() && options.nexthop_hold_time.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_graceful_restart_forms() {
        let line = options("    graceful-restart restart-duration 60;\n    forwarding-cache {\n        threshold suppress 10 reuse 5;\n    }");
        assert_eq!(line.graceful_restart.unwrap().restart_duration.as_deref(), Some("60"));
        assert_eq!(line.forwarding_cache.unwrap().reuse.as_deref(), Some("5"));
        let disabled = options("    graceful-restart {\n        disable;\n    }")
            .graceful_restart
            .unwrap();
        assert!(disabled.disable && disabled.restart_duration.is_none());
        assert!(options("    ignore-stp-topology-change;").graceful_restart.is_none());
    }
}
