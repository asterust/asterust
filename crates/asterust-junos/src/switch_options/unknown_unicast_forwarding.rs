//! `unknown-unicast-forwarding`
//! `unknown-unicast-forwarding { vlan (all | <name>) { interface <name>; } }` in `ethernet-switching-options` and
//! `switch-options`.
//!
//! The interface that receives the unknown unicast packets of a VLAN, which are flooded by default.
//!
//! # See also
//!
//! - [unknown-unicast-forwarding](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/unknown-unicast-forwarding-edit-ethernet-switching-options-qfx-series.html)
//! - [vlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-edit-ethernet-switching-options-unknown-unicast-forwarding-rate-limiting.html)
//! - [interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-edit-ethernet-switching-options-unknown-unicast-forwarding-vlan-rate-limiting.html)

use crate::{args_of, child_block, named_children, split_name};
use asterust::config::ConfigLine;

/// A `vlan` of `unknown-unicast-forwarding`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct UnknownUnicastForwarding {
    /// The VLAN name or `all`.
    pub vlan: String,
    pub interfaces: Vec<String>,
}

/// Reads the `unknown-unicast-forwarding` block of `options`.
pub(crate) fn parse_unknown_unicast_forwarding(options: &ConfigLine) -> Vec<UnknownUnicastForwarding> {
    let Some(block) = child_block(options, "unknown-unicast-forwarding") else {
        return Vec::new();
    };
    named_children(block, "vlan")
        .map(|(vlan, node)| UnknownUnicastForwarding {
            vlan: split_name(vlan).0.to_string(),
            interfaces: args_of(node, "interface").into_iter().map(str::to_string).collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use crate::switch_options::switch_options;
    use asterust::config::juniper;

    const BODY: &str = "    unknown-unicast-forwarding {\n        vlan v10 {\n            interface xe-0/0/1.0;\n        }\n        vlan all {\n            interface xe-0/0/2.0;\n        }\n        vlan v20;\n    }\n";

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_both_hierarchies() {
        let els = switch_options(&juniper::parse_braces(&format!("switch-options {{\n{BODY}}}\n")))
            .unwrap()
            .unknown_unicast_forwarding;
        let non_els = ethernet_switching_options(&juniper::parse_braces(&format!(
            "ethernet-switching-options {{\n{BODY}}}\n"
        )))
        .unwrap()
        .unknown_unicast_forwarding;
        assert_eq!(els, non_els);
        assert_eq!(els.len(), 3);
        assert_eq!(
            (els[0].vlan.as_str(), els[0].interfaces.as_slice()),
            ("v10", ["xe-0/0/1.0".to_string()].as_slice())
        );
        assert_eq!(els[1].vlan, "all");
        assert!(els[2].interfaces.is_empty());
    }
}
