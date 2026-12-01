//! `mdt`
//! `routing-instances { <name> { protocols { pim { mdt { ... } } } } }`.
//!
//! The data multicast distribution trees of a draft-rosen MVPN. The CLI Reference lists `mdt` only under a routing
//! instance, so it is read from the PIM block of an instance.
//!
//! # See also
//!
//! - [mdt](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mdt-edit-routing-instances.html)
//! - [data-mdt-reuse](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/data-mdt-reuse-edit-protocols-mdt.html)
//! - [group-range (Data MDTs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/group-range-edit-routing-instances.html)
//! - [threshold (Routing Instances)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/threshold-edit-routing-instances.html)
//! - [group (Protocols PIM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/group-edit-routing-instances-mdt.html)
//! - [source (Routing Instances)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/source-edit-routing-instances-mdt.html)
//! - [rate (Routing Instances)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rate-edit-routing-instances.html)
//! - [tunnel-limit (Routing Instances)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/tunnel-limit-edit-routing-instances-mdt.html)
//! - [Examples: Configuring Data MDTs](https://networkingdocs.hpe.com/documentation/us/en/software/junos/multicast/topics/topic-map/mcast-data-mdt.html), for the example behind the test

use crate::{arg_of, has_leaf, named_children};
use asterust::config::ConfigLine;

/// A `source <address> { rate <rate>; }` of an MDT threshold.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimMdtSource {
    pub address: String,
    /// Kilobits per second.
    pub rate: Option<String>,
}

/// A `group <address>` of `mdt threshold`, with the sources that create a data MDT.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimMdtGroup {
    pub group: String,
    pub sources: Vec<PimMdtSource>,
}

/// The `mdt` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimMdt {
    pub data_mdt_reuse: bool,
    /// The prefix the data MDT group addresses are taken from.
    pub group_range: Option<String>,
    pub tunnel_limit: Option<String>,
    /// The `group` entries of `threshold`.
    pub thresholds: Vec<PimMdtGroup>,
}

pub(super) fn parse_mdt(mdt: &ConfigLine) -> PimMdt {
    PimMdt {
        data_mdt_reuse: has_leaf(mdt, "data-mdt-reuse"),
        group_range: arg_of(mdt, "group-range").map(str::to_string),
        tunnel_limit: arg_of(mdt, "tunnel-limit").map(str::to_string),
        thresholds: crate::child_block(mdt, "threshold")
            .map(|threshold| {
                named_children(threshold, "group")
                    .map(|(group, entry)| PimMdtGroup {
                        group: group.to_string(),
                        sources: named_children(entry, "source")
                            .map(|(address, source)| PimMdtSource {
                                address: address.to_string(),
                                rate: arg_of(source, "rate").map(str::to_string),
                            })
                            .collect(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use crate::routing_instances::routing_instances;
    use asterust::config::juniper;

    // Adapted from the Multicast Protocols User Guide, Examples: Configuring Data MDTs (Example: Enabling Dynamic Reuse of
    // Data MDT Group Addresses, the `show routing-instances` output); see the README "Sources".
    #[test]
    fn reads_the_guide_data_mdt() {
        let instances = routing_instances(&juniper::parse_braces(
            r#"
routing-instances {
    VPN-A {
        instance-type vrf;
        protocols {
            pim {
                mdt {
                    threshold {
                        group 224.1.1.1/32 {
                            source 192.168.255.245/32 {
                                rate 20;
                            }
                        }
                        group 224.1.1.2/32 {
                            source 192.168.255.245/32 {
                                rate 20;
                            }
                        }
                    }
                    data-mdt-reuse;
                    tunnel-limit 2;
                    group-range 239.1.1.0/30;
                }
            }
        }
    }
}
"#,
        ));
        let mdt = instances[0].pim.as_ref().unwrap().mdt.as_ref().unwrap();
        assert!(mdt.data_mdt_reuse);
        assert_eq!(mdt.tunnel_limit.as_deref(), Some("2"));
        assert_eq!(mdt.group_range.as_deref(), Some("239.1.1.0/30"));
        assert_eq!(mdt.thresholds.len(), 2);
        assert_eq!(mdt.thresholds[0].group, "224.1.1.1/32");
        assert_eq!(mdt.thresholds[0].sources[0].address, "192.168.255.245/32");
        assert_eq!(mdt.thresholds[0].sources[0].rate.as_deref(), Some("20"));
        assert_eq!(mdt.thresholds[1].group, "224.1.1.2/32");
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn mdt_defaults_to_nothing() {
        let instances = routing_instances(&juniper::parse_braces(
            "routing-instances {\n    A {\n        protocols {\n            pim {\n                mdt;\n            }\n        }\n    }\n}\n",
        ));
        let mdt = instances[0].pim.as_ref().unwrap().mdt.as_ref().unwrap();
        assert!(!mdt.data_mdt_reuse && mdt.group_range.is_none() && mdt.tunnel_limit.is_none());
        assert!(mdt.thresholds.is_empty());
    }
}
