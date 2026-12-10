//! `voip`
//! `voip { interface (all | <name> | access-ports) { ... } }` in `ethernet-switching-options` and `switch-options`.
//!
//! The VLAN and forwarding class the voice traffic of an interface uses.
//!
//! # See also
//!
//! - [voip](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/voip-802-1x.html)
//! - [interface (VoIP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-voip-802-1x.html)
//! - [voip-mac-exclusive](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/voip-mac-exclusive-edit-ethernet-switching-options-secure-access-port.html)

use crate::{arg_of, child_block, has_leaf, list_values, named_children, split_name};
use asterust::config::ConfigLine;

/// An `interface` of `voip`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VoipInterface {
    /// The interface name, `all` or `access-ports`.
    pub name: String,
    pub forwarding_class: Option<String>,
    pub vlan: Option<String>,
    /// Only voice devices are allowed to send voice traffic on the interface.
    pub voip_mac_exclusive: bool,
}

/// Reads the `voip` block of `options`; an `interface [ a b ]` list gives one entry per name.
pub(crate) fn parse_voip(options: &ConfigLine) -> Vec<VoipInterface> {
    let Some(block) = child_block(options, "voip") else {
        return Vec::new();
    };
    let mut interfaces = Vec::new();
    for (arg, interface) in named_children(block, "interface") {
        let names = if arg.starts_with('[') {
            list_values(arg)
        } else {
            vec![split_name(arg).0.to_string()]
        };
        for name in names {
            interfaces.push(VoipInterface {
                name,
                forwarding_class: arg_of(interface, "forwarding-class").map(str::to_string),
                vlan: arg_of(interface, "vlan").map(str::to_string),
                voip_mac_exclusive: has_leaf(interface, "voip-mac-exclusive"),
            });
        }
    }
    interfaces
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use crate::switch_options::switch_options;
    use asterust::config::juniper;

    const BODY: &str = "    voip {\n        interface access-ports {\n            vlan voice;\n            forwarding-class assured-forwarding;\n        }\n        interface [ ge-0/0/1.0 ge-0/0/2.0 ] {\n            vlan voice2;\n            voip-mac-exclusive;\n        }\n        interface all;\n    }\n";

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_both_hierarchies() {
        let els = switch_options(&juniper::parse_braces(&format!("switch-options {{\n{BODY}}}\n")))
            .unwrap()
            .voip;
        let non_els = ethernet_switching_options(&juniper::parse_braces(&format!(
            "ethernet-switching-options {{\n{BODY}}}\n"
        )))
        .unwrap()
        .voip;
        assert_eq!(els, non_els);
        let names: Vec<_> = els.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["access-ports", "ge-0/0/1.0", "ge-0/0/2.0", "all"]);
        assert_eq!(els[0].vlan.as_deref(), Some("voice"));
        assert_eq!(els[0].forwarding_class.as_deref(), Some("assured-forwarding"));
        assert!(!els[0].voip_mac_exclusive);
        assert!(els[1].voip_mac_exclusive && els[2].voip_mac_exclusive);
        assert!(els[3].vlan.is_none());
    }
}
