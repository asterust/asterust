//! `radius-options`
//! `interfaces { <name> { radius-options { nas-port-options <name> { ... } } } }`.
//!
//! # See also
//!
//! - [radius-options (Interfaces)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/radius-options-edit-interfaces.html)
//! - [nas-port-options (RADIUS Options)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/nas-port-options-edit-interfaces-radius-options.html)

use crate::{arg_of, args_of, child_block, has_leaf, named_children};
use asterust::config::ConfigLine;

/// The `nas-port-extended-format` widths, in bits.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct NasPortExtendedFormat {
    pub adapter_width: Option<String>,
    pub ae_width: Option<String>,
    pub port_width: Option<String>,
    pub slot_width: Option<String>,
    pub stacked: bool,
    pub stacked_vlan_width: Option<String>,
    pub vci_width: Option<String>,
    pub vlan_width: Option<String>,
    pub vpi_width: Option<String>,
}

/// A `nas-port-options <name>` set of the RADIUS options.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct NasPortOptions {
    pub name: String,
    pub nas_port_extended_format: Option<NasPortExtendedFormat>,
    pub nas_port_type: Option<String>,
    /// Each `stacked-vlan-ranges`, e.g. `any` or `100-200,any`.
    pub stacked_vlan_ranges: Vec<String>,
    /// Each `vlan-ranges`, e.g. `any` or `100-200`.
    pub vlan_ranges: Vec<String>,
}

/// The `radius-options` of an interface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RadiusOptions {
    pub nas_port_options: Vec<NasPortOptions>,
}

fn parse_format(format: &ConfigLine) -> NasPortExtendedFormat {
    let width = |keyword| arg_of(format, keyword).map(str::to_string);
    NasPortExtendedFormat {
        adapter_width: width("adapter-width"),
        ae_width: width("ae-width"),
        port_width: width("port-width"),
        slot_width: width("slot-width"),
        stacked: has_leaf(format, "stacked"),
        stacked_vlan_width: width("stacked-vlan-width"),
        vci_width: width("vci-width"),
        vlan_width: width("vlan-width"),
        vpi_width: width("vpi-width"),
    }
}

pub(super) fn parse_radius_options(options: &ConfigLine) -> RadiusOptions {
    RadiusOptions {
        nas_port_options: named_children(options, "nas-port-options")
            .map(|(name, set)| NasPortOptions {
                name: name.to_string(),
                nas_port_extended_format: child_block(set, "nas-port-extended-format").map(parse_format),
                nas_port_type: arg_of(set, "nas-port-type").map(str::to_string),
                stacked_vlan_ranges: args_of(set, "stacked-vlan-ranges")
                    .into_iter()
                    .map(str::to_string)
                    .collect(),
                vlan_ranges: args_of(set, "vlan-ranges").into_iter().map(str::to_string).collect(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::interfaces::interfaces;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn extracts_radius_options() {
        let ifaces = interfaces(&juniper::parse_braces(
            r#"
interfaces {
    ge-1/0/0 {
        radius-options {
            nas-port-options NAS1 {
                nas-port-extended-format {
                    adapter-width 3;
                    port-width 4;
                    slot-width 4;
                    stacked;
                    stacked-vlan-width 12;
                    vlan-width 12;
                }
                nas-port-type ethernet;
                stacked-vlan-ranges 100-200,any;
                vlan-ranges any;
            }
            nas-port-options NAS2 {
                nas-port-type virtual;
            }
        }
    }
}
"#,
        ));
        let radius = ifaces[0].radius_options.as_ref().unwrap();
        assert_eq!(radius.nas_port_options.len(), 2);
        let first = &radius.nas_port_options[0];
        assert_eq!(first.name, "NAS1");
        assert_eq!(first.nas_port_type.as_deref(), Some("ethernet"));
        assert_eq!(first.stacked_vlan_ranges, ["100-200,any"]);
        assert_eq!(first.vlan_ranges, ["any"]);
        let format = first.nas_port_extended_format.as_ref().unwrap();
        assert_eq!(format.adapter_width.as_deref(), Some("3"));
        assert_eq!(format.port_width.as_deref(), Some("4"));
        assert_eq!(format.slot_width.as_deref(), Some("4"));
        assert!(format.stacked);
        assert_eq!(format.stacked_vlan_width.as_deref(), Some("12"));
        assert_eq!(format.vlan_width.as_deref(), Some("12"));
        assert!(format.ae_width.is_none() && format.vci_width.is_none() && format.vpi_width.is_none());
        let second = &radius.nas_port_options[1];
        assert_eq!(second.nas_port_type.as_deref(), Some("virtual"));
        assert!(second.nas_port_extended_format.is_none() && second.vlan_ranges.is_empty());
    }
}
