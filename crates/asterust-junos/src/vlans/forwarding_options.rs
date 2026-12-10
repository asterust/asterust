//! `forwarding-options`
//! `vlans { <name> { forwarding-options { ... } } }`.
//!
//! `dhcp-security`, `fip-security`, `filter` and `flood` are read; the other statements are not extracted so far.
//!
//! # See also
//!
//! - [forwarding-options (Bridge Domains or VLANs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/forwarding-options-edit-po.html)
//! - [fip-security](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/fip-security-edit-vlans-fip-snooping.html)
//! - [examine-vn2vf](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vn2vf-edit-vlans-fip-snooping.html)
//! - [examine-vn2vn](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/examine-vn2vn-edit-ethernet-switching-options.html)
//! - [beacon-period](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/beacon-period-edit-ethernet-switching-options.html)
//! - [fc-map](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/fc-map-edit-ethernet-switching-options.html)
//! - [interface (FIP Snooping)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-edit-fip-security-fip-snooping.html)
//! - [fcoe-trusted](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/fcoe-trusted-edit-ethernet-switching-options.html)
//! - [no-fcoe-trusted](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-fcoe-trusted-edit-ethernet-switching-options.html)
//! - [filter (VLANs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/filter-bridging-ex-series.html)
//! - [flood (VLANs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/flood-edit-vlans.html)
//! - [Example: Configuring VN2VN_Port FIP Snooping (FCoE Hosts Directly Connected to the Same FCoE Transit Switch)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/storage/topics/example/fibre-channel-vn2vn-port-snooping-direct-connect-same-transit-switch-els.html), for the example behind the test
//! - [Enabling VN2VN_Port FIP Snooping and Configuring the Beacon Period on an FCoE Transit Switch](https://networkingdocs.hpe.com/documentation/us/en/software/junos/storage/topics/task/fibre-channel-vn2vn-port-snooping-and-beacon-period-cli.html), for the ELS statement

use super::dhcp_security::{parse_dhcp_security, VlanDhcpSecurity};
use crate::{arg_of, args_of, child_block, has_leaf, named_children, split_name, statement_words, value_after};
use asterust::config::ConfigLine;

/// An `interface <name>` of `fip-security`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanFipInterface {
    pub name: String,
    /// `Some(true)` for `fcoe-trusted`, `Some(false)` for `no-fcoe-trusted`.
    pub fcoe_trusted: Option<bool>,
}

/// The `fip-security` statement: FIP snooping of an FCoE VLAN on a switch with the Enhanced Layer 2 Software.
///
/// The original CLI configures it at `ethernet-switching-options secure-access-port`, which `ethernet_switching_options` reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanFipSecurity {
    /// `examine-vn2vf`: VN_Port to VF_Port FIP snooping.
    pub examine_vn2vf: bool,
    /// `examine-vn2vn`: VN_Port to VN_Port FIP snooping. A VLAN cannot do both.
    pub examine_vn2vn: bool,
    /// Milliseconds, from `examine-vn2vn { beacon-period ...; }`.
    pub beacon_period: Option<String>,
    /// The FCoE mapped address prefix.
    pub fc_map: Option<String>,
    pub interfaces: Vec<VlanFipInterface>,
}

/// The `forwarding-options` of a VLAN.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct VlanForwardingOptions {
    pub dhcp_security: Option<VlanDhcpSecurity>,
    pub fip_security: Option<VlanFipSecurity>,
    /// The filter of `flood { input <filter>; }`.
    pub flood_input: Option<String>,
    /// The filter of `filter input <filter>;`.
    pub filter_input: Option<String>,
    /// The filter of `filter output <filter>;`.
    pub filter_output: Option<String>,
}

/// The filter of `filter (input | output) <name>;` in `parent`.
pub(super) fn filter_of(parent: &ConfigLine, direction: &str) -> Option<String> {
    args_of(parent, "filter")
        .into_iter()
        .map(split_name)
        .find(|(kind, _)| *kind == direction)
        .map(|(_, filter)| filter.to_string())
}

/// The filter of `flood { input <name>; }` in `parent`.
pub(super) fn flood_input_of(parent: &ConfigLine) -> Option<String> {
    statement_words(parent, "flood").and_then(|words| value_after(&words, "input"))
}

fn parse_fip_security(fip: &ConfigLine) -> VlanFipSecurity {
    let vn2vn = child_block(fip, "examine-vn2vn");
    VlanFipSecurity {
        examine_vn2vf: has_leaf(fip, "examine-vn2vf"),
        examine_vn2vn: vn2vn.is_some(),
        beacon_period: vn2vn
            .and_then(|block| arg_of(block, "beacon-period"))
            .or_else(|| arg_of(fip, "beacon-period"))
            .map(str::to_string),
        fc_map: arg_of(fip, "fc-map").map(str::to_string),
        interfaces: named_children(fip, "interface")
            .map(|(name, interface)| VlanFipInterface {
                name: name.to_string(),
                fcoe_trusted: if has_leaf(interface, "fcoe-trusted") {
                    Some(true)
                } else if has_leaf(interface, "no-fcoe-trusted") {
                    Some(false)
                } else {
                    None
                },
            })
            .collect(),
    }
}

pub(super) fn parse_forwarding_options(options: &ConfigLine) -> VlanForwardingOptions {
    VlanForwardingOptions {
        dhcp_security: child_block(options, "dhcp-security").map(parse_dhcp_security),
        fip_security: child_block(options, "fip-security").map(parse_fip_security),
        flood_input: flood_input_of(options),
        filter_input: filter_of(options, "input"),
        filter_output: filter_of(options, "output"),
    }
}

#[cfg(test)]
mod tests {
    use crate::vlans::vlans;
    use asterust::config::juniper;

    // Adapted from the Storage User Guide, Example: Configuring VN2VN_Port FIP Snooping (FCoE Hosts Directly Connected to
    // the Same FCoE Transit Switch) (the `set vlans vlan200` commands, written in the brace form); see the README
    // "Sources".
    #[test]
    fn reads_the_guide_vn2vn_snooping() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    vlan200 {
        vlan-id 200;
        forwarding-options {
            fip-security {
                examine-vn2vn {
                    beacon-period 90000;
                }
            }
        }
    }
}
"#,
        ));
        assert_eq!(vlans[0].vlan_id.as_deref(), Some("200"));
        let options = vlans[0].forwarding_options.as_ref().unwrap();
        let fip = options.fip_security.as_ref().unwrap();
        assert!(fip.examine_vn2vn && !fip.examine_vn2vf);
        assert_eq!(fip.beacon_period.as_deref(), Some("90000"));
        assert!(fip.fc_map.is_none() && fip.interfaces.is_empty());
        assert!(options.filter_input.is_none() && options.flood_input.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_fip_security_statements() {
        let vlans = vlans(&juniper::parse_braces(
            r#"
vlans {
    fcoe {
        forwarding-options {
            fip-security {
                examine-vn2vf;
                fc-map 0efc00;
                beacon-period 45000;
                interface xe-0/0/1.0 {
                    fcoe-trusted;
                }
                interface xe-0/0/2.0 {
                    no-fcoe-trusted;
                }
                interface xe-0/0/3.0;
            }
            filter input in-filter;
            filter output out-filter;
            flood {
                input flood-filter;
            }
        }
    }
    other {
        forwarding-options;
    }
    none;
}
"#,
        ));
        let options = vlans[0].forwarding_options.as_ref().unwrap();
        let fip = options.fip_security.as_ref().unwrap();
        assert!(fip.examine_vn2vf && !fip.examine_vn2vn);
        assert_eq!(fip.fc_map.as_deref(), Some("0efc00"));
        assert_eq!(fip.beacon_period.as_deref(), Some("45000"));
        assert_eq!(fip.interfaces.len(), 3);
        assert_eq!(fip.interfaces[0].name, "xe-0/0/1.0");
        assert_eq!(fip.interfaces[0].fcoe_trusted, Some(true));
        assert_eq!(fip.interfaces[1].fcoe_trusted, Some(false));
        assert_eq!(fip.interfaces[2].fcoe_trusted, None);
        assert_eq!(options.filter_input.as_deref(), Some("in-filter"));
        assert_eq!(options.filter_output.as_deref(), Some("out-filter"));
        assert_eq!(options.flood_input.as_deref(), Some("flood-filter"));
        let other = vlans[1].forwarding_options.as_ref().unwrap();
        assert!(other.fip_security.is_none() && other.filter_input.is_none());
        assert!(vlans[2].forwarding_options.is_none());
    }
}
