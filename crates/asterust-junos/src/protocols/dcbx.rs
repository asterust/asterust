//! `dcbx`
//! `protocols { dcbx { ... } }`.
//!
//! The Data Center Bridging Capability Exchange protocol.
//!
//! # See also
//!
//! - [dcbx](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dcbx-edit-protocols.html)
//! - [interface (DCBX)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-edit-protocols-dcbx.html)
//! - [disable (DCBX)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/disable-edit-protocols-dcbx.html)
//! - [application-map (DCBX)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/application-map-edit-protocols-dcbx.html)
//! - [applications (DCBX)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/applications-edit-protocols.html)
//! - [fcoe](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/fcoe-edit-protocols.html)
//! - [enhanced-transmission-selection](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/enhanced-transmission-selection-edit-protocols.html)
//! - [recommendation-tlv](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/recommendation-tlv-edit-dcbx-qfx-series.html)
//! - [no-recommendation-tlv](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-recommendation-tlv-edit-dcbx-qfx-series.html)
//! - [dcbx-version](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mode-edit-dcbx-qfx-series.html)
//! - [priority-flow-control](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/priority-flow-control-edit-protocols.html)
//! - [Example: Configuring DCBX Application Protocol TLV Exchange](https://networkingdocs.hpe.com/documentation/us/en/software/junos/traffic-mgmt-qfx/topics/example/dcbx-application-tlv-exchange-configuring.html), for the examples behind the tests

use crate::{arg_of, child_block, has_leaf, named_children, top_level};
use asterust::config::{Config, ConfigLine};

/// The `applications` block of a DCBX interface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DcbxApplications {
    pub no_auto_negotiation: bool,
    /// `fcoe` is configured.
    pub fcoe: bool,
    /// `fcoe { no-auto-negotiation; }`.
    pub fcoe_no_auto_negotiation: bool,
}

/// The `enhanced-transmission-selection` block of a DCBX interface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DcbxEnhancedTransmissionSelection {
    pub no_auto_negotiation: bool,
    pub no_recommendation_tlv: bool,
    /// `recommendation-tlv` is configured.
    pub recommendation_tlv: bool,
    /// `recommendation-tlv { no-auto-negotiation; }`.
    pub recommendation_tlv_no_auto_negotiation: bool,
}

/// An `interface <name>` of DCBX; the name can be `all`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DcbxInterface {
    pub name: String,
    pub disable: bool,
    /// The `policy-options application-maps` entry applied to the interface.
    pub application_map: Option<String>,
    pub applications: Option<DcbxApplications>,
    pub enhanced_transmission_selection: Option<DcbxEnhancedTransmissionSelection>,
    /// `auto-negotiate`, `ieee-dcbx` or `dcbx-version-1.01`.
    pub dcbx_version: Option<String>,
    /// `priority-flow-control { no-auto-negotiation; }` is configured.
    pub priority_flow_control_no_auto_negotiation: bool,
    /// `priority-flow-control` is configured.
    pub priority_flow_control: bool,
}

/// The `protocols dcbx` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Dcbx {
    pub disable: bool,
    pub interfaces: Vec<DcbxInterface>,
}

fn parse_interface(name: &str, interface: &ConfigLine) -> DcbxInterface {
    let pfc = child_block(interface, "priority-flow-control");
    DcbxInterface {
        name: name.to_string(),
        disable: has_leaf(interface, "disable"),
        application_map: arg_of(interface, "application-map").map(str::to_string),
        applications: child_block(interface, "applications").map(|applications| {
            let fcoe = child_block(applications, "fcoe");
            DcbxApplications {
                no_auto_negotiation: has_leaf(applications, "no-auto-negotiation"),
                fcoe: fcoe.is_some(),
                fcoe_no_auto_negotiation: fcoe.is_some_and(|f| has_leaf(f, "no-auto-negotiation")),
            }
        }),
        enhanced_transmission_selection: child_block(interface, "enhanced-transmission-selection").map(|ets| {
            let recommendation = child_block(ets, "recommendation-tlv");
            DcbxEnhancedTransmissionSelection {
                no_auto_negotiation: has_leaf(ets, "no-auto-negotiation"),
                no_recommendation_tlv: has_leaf(ets, "no-recommendation-tlv"),
                recommendation_tlv: recommendation.is_some(),
                recommendation_tlv_no_auto_negotiation: recommendation
                    .is_some_and(|r| has_leaf(r, "no-auto-negotiation")),
            }
        }),
        dcbx_version: arg_of(interface, "dcbx-version").map(str::to_string),
        priority_flow_control_no_auto_negotiation: pfc.is_some_and(|p| has_leaf(p, "no-auto-negotiation")),
        priority_flow_control: pfc.is_some(),
    }
}

/// Returns the `protocols dcbx` block, or `None` if DCBX is not configured.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::protocols::dcbx::dcbx;
///
/// let config = juniper::parse_braces(
///     "protocols {\n    dcbx {\n        interface xe-0/0/10 {\n            application-map fcoe-map;\n        }\n    }\n}\n",
/// );
/// let dcbx = dcbx(&config).unwrap();
/// assert_eq!(dcbx.interfaces[0].application_map.as_deref(), Some("fcoe-map"));
/// ```
pub fn dcbx(config: &Config) -> Option<Dcbx> {
    let block = child_block(top_level(config, "protocols")?, "dcbx")?;
    Some(Dcbx {
        disable: has_leaf(block, "disable"),
        interfaces: named_children(block, "interface")
            .map(|(name, interface)| parse_interface(name, interface))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    // Adapted from the Traffic Management User Guide (QFX Series Switches and EX4600 Switches), Example: Configuring DCBX
    // Application Protocol TLV Exchange (the `show protocols dcbx` output); see the README "Sources".
    #[test]
    fn reads_the_guide_application_maps() {
        let dcbx = dcbx(&juniper::parse_braces(
            r#"
protocols {
    dcbx {
        interface xe-0/0/10.0 {
            application-map dcbx-iscsi-fcoe-app-map;
        }
        interface xe-0/0/11.0 {
            application-map dcbx-iscsi-ptp-app-map;
        }
    }
}
"#,
        ))
        .unwrap();
        assert!(!dcbx.disable);
        assert_eq!(dcbx.interfaces.len(), 2);
        assert_eq!(dcbx.interfaces[0].name, "xe-0/0/10.0");
        assert_eq!(
            dcbx.interfaces[0].application_map.as_deref(),
            Some("dcbx-iscsi-fcoe-app-map")
        );
        assert_eq!(
            dcbx.interfaces[1].application_map.as_deref(),
            Some("dcbx-iscsi-ptp-app-map")
        );
        assert!(dcbx.interfaces[1].applications.is_none() && !dcbx.interfaces[1].disable);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_interface_options() {
        let dcbx = dcbx(&juniper::parse_braces(
            r#"
protocols {
    dcbx {
        disable;
        interface all {
            disable;
            dcbx-version ieee-dcbx;
        }
        interface xe-0/0/1 {
            applications {
                no-auto-negotiation;
                fcoe {
                    no-auto-negotiation;
                }
            }
            enhanced-transmission-selection {
                no-auto-negotiation;
                no-recommendation-tlv;
                recommendation-tlv {
                    no-auto-negotiation;
                }
            }
            priority-flow-control {
                no-auto-negotiation;
            }
        }
        interface xe-0/0/2 {
            applications {
                fcoe;
            }
            enhanced-transmission-selection {
                recommendation-tlv;
            }
        }
    }
}
"#,
        ))
        .unwrap();
        assert!(dcbx.disable);
        let all = &dcbx.interfaces[0];
        assert_eq!(all.name, "all");
        assert!(all.disable);
        assert_eq!(all.dcbx_version.as_deref(), Some("ieee-dcbx"));
        assert!(
            all.applications.is_none() && all.enhanced_transmission_selection.is_none() && !all.priority_flow_control
        );
        let full = &dcbx.interfaces[1];
        let applications = full.applications.as_ref().unwrap();
        assert!(applications.no_auto_negotiation && applications.fcoe && applications.fcoe_no_auto_negotiation);
        let ets = full.enhanced_transmission_selection.as_ref().unwrap();
        assert!(ets.no_auto_negotiation && ets.no_recommendation_tlv && ets.recommendation_tlv);
        assert!(ets.recommendation_tlv_no_auto_negotiation);
        assert!(full.priority_flow_control && full.priority_flow_control_no_auto_negotiation);
        let bare = &dcbx.interfaces[2];
        let applications = bare.applications.as_ref().unwrap();
        assert!(applications.fcoe && !applications.fcoe_no_auto_negotiation && !applications.no_auto_negotiation);
        let ets = bare.enhanced_transmission_selection.as_ref().unwrap();
        assert!(ets.recommendation_tlv && !ets.recommendation_tlv_no_auto_negotiation && !ets.no_auto_negotiation);
    }

    #[test]
    fn dcbx_is_optional() {
        assert!(dcbx(&juniper::parse_braces(
            "protocols {\n    mpls {\n        interface all;\n    }\n}\n"
        ))
        .is_none());
    }
}
