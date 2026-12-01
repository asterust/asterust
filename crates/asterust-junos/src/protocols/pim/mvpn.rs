//! `mvpn`
//! `routing-instances { <name> { protocols { pim { mvpn { ... } } } } }`.
//!
//! The draft-rosen MVPN control plane. The CLI Reference lists this `mvpn` only under a routing instance, so it is read
//! from the PIM block of an instance.
//!
//! # See also
//!
//! - [mvpn (Draft-Rosen MVPN)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mvpn-edit-routing-instances-protocols-pim.html)
//! - [autodiscovery](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/autodiscovery-edit-routing-instances.html)
//! - [inet-mdt](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/inet-mdt-edit-routing-instances.html)
//! - [Example: Configuring Source-Specific Draft-Rosen 7 Multicast VPNs](https://networkingdocs.hpe.com/documentation/us/en/software/junos/multicast/topics/topic-map/mcast-mvpns-draft-rosen-7.html), for the example behind the test

use crate::{child_block, has_leaf};
use asterust::config::ConfigLine;

/// A `family (inet | inet6)` of `mvpn`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimMvpnFamily {
    pub family: String,
    pub disable: bool,
    /// `autodiscovery { inet-mdt; }`: PEs are discovered with the MDT-SAFI NLRI.
    pub autodiscovery_inet_mdt: bool,
}

/// The `mvpn` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimMvpn {
    pub families: Vec<PimMvpnFamily>,
}

pub(super) fn parse_mvpn(mvpn: &ConfigLine) -> PimMvpn {
    let families = child_block(mvpn, "family");
    PimMvpn {
        families: ["inet", "inet6"]
            .into_iter()
            .filter_map(|name| {
                let family = families.and_then(|f| child_block(f, name))?;
                Some(PimMvpnFamily {
                    family: name.to_string(),
                    disable: has_leaf(family, "disable"),
                    autodiscovery_inet_mdt: child_block(family, "autodiscovery")
                        .is_some_and(|a| has_leaf(a, "inet-mdt")),
                })
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::routing_instances::routing_instances;
    use asterust::config::juniper;

    // Adapted from the Multicast Protocols User Guide, Example: Configuring Source-Specific Draft-Rosen 7 Multicast VPNs
    // (the `set routing-instances ce1 protocols pim mvpn family inet autodiscovery inet-mdt` line, written in the brace
    // form); see the README "Sources".
    #[test]
    fn reads_the_guide_autodiscovery() {
        let instances = routing_instances(&juniper::parse_braces(
            r#"
routing-instances {
    ce1 {
        instance-type vrf;
        protocols {
            pim {
                mvpn {
                    family {
                        inet {
                            autodiscovery {
                                inet-mdt;
                            }
                        }
                    }
                }
                interface lo0.1;
            }
        }
    }
}
"#,
        ));
        let pim = instances[0].pim.as_ref().unwrap();
        let mvpn = pim.mvpn.as_ref().unwrap();
        assert_eq!(mvpn.families.len(), 1);
        assert_eq!(mvpn.families[0].family, "inet");
        assert!(mvpn.families[0].autodiscovery_inet_mdt && !mvpn.families[0].disable);
        assert_eq!(pim.interfaces[0].name, "lo0.1");
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_disabled_families() {
        let instances = routing_instances(&juniper::parse_braces(
            r#"
routing-instances {
    A {
        protocols {
            pim {
                mvpn {
                    family {
                        inet {
                            disable;
                        }
                        inet6 {
                            autodiscovery {
                                inet-mdt;
                            }
                        }
                    }
                }
            }
        }
    }
    B {
        protocols {
            pim {
                interface all;
            }
        }
    }
}
"#,
        ));
        let mvpn = instances[0].pim.as_ref().unwrap().mvpn.as_ref().unwrap();
        assert!(mvpn.families[0].disable && !mvpn.families[0].autodiscovery_inet_mdt);
        assert_eq!(mvpn.families[1].family, "inet6");
        assert!(mvpn.families[1].autodiscovery_inet_mdt);
        assert!(instances[1].pim.as_ref().unwrap().mvpn.is_none());
    }
}
