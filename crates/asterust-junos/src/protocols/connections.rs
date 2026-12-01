//! `connections`
//! `protocols { connections { ... } }`.
//!
//! The circuit cross-connects (CCC and TCC) that switch traffic between interfaces and LSPs.
//!
//! # See also
//!
//! - [connections (Circuits)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/connections-edit-protocols.html)
//! - [connections (MPLS)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/connections-edit-protocols-mpls-ex-series.html)
//! - [interface-switch](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-switch-edit-protocols-connections.html)
//! - [lsp-switch](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/lsp-switch-edit-protocols-connections.html)
//! - [remote-interface-switch](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/remote-interface-switch-edit-protocols-mpls-ex-series.html)
//! - [p2mp-transmit-switch](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/p2mp-transmit-switch-edit-protocols-connections.html)
//! - [p2mp-receive-switch](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/p2mp-receive-switch-edit-protocols-connections.html)
//! - [output-interface (p2mp-transmit-switch)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/output-interface-edit-protocols-connections-p2mp-transmit-switch.html)
//! - [CCC, TCC, and Ethernet Over MPLS Configuration](https://networkingdocs.hpe.com/documentation/us/en/software/junos/mpls/topics/topic-map/ccc-tcc-layer-2-5-switching-configuration.html), for the examples behind the tests

use crate::{arg_of, args_of, child_block, list_values, named_children, top_level};
use asterust::config::{Config, ConfigLine};

/// An `interface-switch <name>`: a Layer 2 switch between two logical interfaces.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConnectionInterfaceSwitch {
    pub name: String,
    /// The `interface` names with their unit, e.g. `so-1/0/0.1`.
    pub interfaces: Vec<String>,
}

/// An `lsp-switch <name>`: stitches two LSPs together.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConnectionLspSwitch {
    pub name: String,
    pub transmit_lsp: Option<String>,
    pub receive_lsp: Option<String>,
}

/// A `remote-interface-switch <name>`: an MPLS tunnel between an interface and a pair of LSPs.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConnectionRemoteInterfaceSwitch {
    pub name: String,
    pub interfaces: Vec<String>,
    pub transmit_lsp: Option<String>,
    pub receive_lsp: Option<String>,
}

/// A `p2mp-transmit-switch <name>`: switches an interface to a point-to-multipoint LSP.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConnectionP2mpTransmitSwitch {
    pub name: String,
    pub input_interface: Option<String>,
    pub transmit_p2mp_lsp: Option<String>,
    /// The local receivers of `output-interface [ ... ]`.
    pub output_interfaces: Vec<String>,
}

/// A `p2mp-receive-switch <name>`: switches a point-to-multipoint LSP to interfaces.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConnectionP2mpReceiveSwitch {
    pub name: String,
    pub output_interfaces: Vec<String>,
    pub receive_p2mp_lsp: Option<String>,
}

/// The `protocols connections` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Connections {
    pub interface_switches: Vec<ConnectionInterfaceSwitch>,
    pub lsp_switches: Vec<ConnectionLspSwitch>,
    pub remote_interface_switches: Vec<ConnectionRemoteInterfaceSwitch>,
    pub p2mp_transmit_switches: Vec<ConnectionP2mpTransmitSwitch>,
    pub p2mp_receive_switches: Vec<ConnectionP2mpReceiveSwitch>,
}

fn interfaces(switch: &ConfigLine) -> Vec<String> {
    args_of(switch, "interface").into_iter().map(str::to_string).collect()
}

fn output_interfaces(switch: &ConfigLine) -> Vec<String> {
    args_of(switch, "output-interface")
        .into_iter()
        .flat_map(list_values)
        .collect()
}

/// Returns the `protocols connections` block, or `None` if it is not configured.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::protocols::connections::connections;
///
/// let config = juniper::parse_braces(
///     "protocols {\n    connections {\n        interface-switch sw {\n            interface ge-0/0/0.0;\n            interface ge-0/0/1.0;\n        }\n    }\n}\n",
/// );
/// let connections = connections(&config).unwrap();
/// assert_eq!(connections.interface_switches[0].interfaces, ["ge-0/0/0.0", "ge-0/0/1.0"]);
/// ```
pub fn connections(config: &Config) -> Option<Connections> {
    let block = child_block(top_level(config, "protocols")?, "connections")?;
    let field = |switch: &ConfigLine, keyword: &str| arg_of(switch, keyword).map(str::to_string);
    Some(Connections {
        interface_switches: named_children(block, "interface-switch")
            .map(|(name, switch)| ConnectionInterfaceSwitch {
                name: name.to_string(),
                interfaces: interfaces(switch),
            })
            .collect(),
        lsp_switches: named_children(block, "lsp-switch")
            .map(|(name, switch)| ConnectionLspSwitch {
                name: name.to_string(),
                transmit_lsp: field(switch, "transmit-lsp"),
                receive_lsp: field(switch, "receive-lsp"),
            })
            .collect(),
        remote_interface_switches: named_children(block, "remote-interface-switch")
            .map(|(name, switch)| ConnectionRemoteInterfaceSwitch {
                name: name.to_string(),
                interfaces: interfaces(switch),
                transmit_lsp: field(switch, "transmit-lsp"),
                receive_lsp: field(switch, "receive-lsp"),
            })
            .collect(),
        p2mp_transmit_switches: named_children(block, "p2mp-transmit-switch")
            .map(|(name, switch)| ConnectionP2mpTransmitSwitch {
                name: name.to_string(),
                input_interface: field(switch, "input-interface"),
                transmit_p2mp_lsp: field(switch, "transmit-p2mp-lsp"),
                output_interfaces: output_interfaces(switch),
            })
            .collect(),
        p2mp_receive_switches: named_children(block, "p2mp-receive-switch")
            .map(|(name, switch)| ConnectionP2mpReceiveSwitch {
                name: name.to_string(),
                output_interfaces: output_interfaces(switch),
                receive_p2mp_lsp: field(switch, "receive-p2mp-lsp"),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    // Adapted from the MPLS Applications User Guide, CCC, TCC, and Ethernet Over MPLS Configuration: the `connections`
    // blocks of the Layer 2 switching and LSP tunnel cross-connect examples; see the README "Sources".
    #[test]
    fn reads_the_guide_cross_connects() {
        let switching = connections(&juniper::parse_braces(
            r#"
protocols {
    connections {
        interface-switch router-a-to-router-c {
            interface so-1/0/0.1;
            interface so-2/0/0.2;
        }
        interface-switch layer2-sw {
            interface ge-2/1/0.0;
            interface ge-2/2/0.0;
        }
    }
}
"#,
        ))
        .unwrap();
        assert_eq!(switching.interface_switches.len(), 2);
        assert_eq!(switching.interface_switches[0].name, "router-a-to-router-c");
        assert_eq!(switching.interface_switches[0].interfaces, ["so-1/0/0.1", "so-2/0/0.2"]);
        assert_eq!(switching.interface_switches[1].interfaces, ["ge-2/1/0.0", "ge-2/2/0.0"]);
        assert!(switching.remote_interface_switches.is_empty());

        let tunnel = connections(&juniper::parse_braces(
            r#"
protocols {
    connections {
        remote-interface-switch router-b-to-router-c {
            interface at-7/1/1.1;
            transmit-lsp lsp1;
            receive-lsp lsp2;
        }
    }
}
"#,
        ))
        .unwrap();
        let switch = &tunnel.remote_interface_switches[0];
        assert_eq!(switch.name, "router-b-to-router-c");
        assert_eq!(switch.interfaces, ["at-7/1/1.1"]);
        assert_eq!(switch.transmit_lsp.as_deref(), Some("lsp1"));
        assert_eq!(switch.receive_lsp.as_deref(), Some("lsp2"));
    }

    // Adapted from the same page: the point-to-multipoint switches (the local receivers are the guide's
    // `output-interface [fe-1/3/2.0 fe-1/3/3.0]`); the `p2mp-receive-switch` is written from its CLI Reference page.
    #[test]
    fn reads_the_point_to_multipoint_switches() {
        let connections = connections(&juniper::parse_braces(
            r#"
protocols {
    connections {
        p2mp-transmit-switch pc-ccc {
            input-interface fe-1/3/1.0;
            transmit-p2mp-lsp myp2mp;
            output-interface [ fe-1/3/2.0 fe-1/3/3.0 ];
        }
        p2mp-receive-switch rx {
            output-interface [ fe-2/0/0.0 ];
            receive-p2mp-lsp inbound;
        }
        lsp-switch stitch {
            transmit-lsp a;
            receive-lsp b;
        }
    }
}
"#,
        ))
        .unwrap();
        let transmit = &connections.p2mp_transmit_switches[0];
        assert_eq!(transmit.name, "pc-ccc");
        assert_eq!(transmit.input_interface.as_deref(), Some("fe-1/3/1.0"));
        assert_eq!(transmit.transmit_p2mp_lsp.as_deref(), Some("myp2mp"));
        assert_eq!(transmit.output_interfaces, ["fe-1/3/2.0", "fe-1/3/3.0"]);
        let receive = &connections.p2mp_receive_switches[0];
        assert_eq!(receive.output_interfaces, ["fe-2/0/0.0"]);
        assert_eq!(receive.receive_p2mp_lsp.as_deref(), Some("inbound"));
        let stitch = &connections.lsp_switches[0];
        assert_eq!(stitch.transmit_lsp.as_deref(), Some("a"));
        assert_eq!(stitch.receive_lsp.as_deref(), Some("b"));
    }

    #[test]
    fn connections_are_optional() {
        assert!(connections(&juniper::parse_braces(
            "protocols {\n    mpls {\n        interface all;\n    }\n}\n"
        ))
        .is_none());
    }
}
