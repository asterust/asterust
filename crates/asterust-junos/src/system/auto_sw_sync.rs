//! `auto-sw-sync`
//! `system { auto-sw-sync node <name> (enable | disable); }` (Junos OS Evolved).
//!
//! # See also
//!
//! - [auto-sw-sync](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/auto-sw-sync-edit-system.html)

use crate::{args_of, value_after};
use asterust::config::ConfigLine;

/// An `auto-sw-sync node <name>` statement.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AutoSwSync {
    pub node: String,
    /// `Some(true)` for `enable`, `Some(false)` for `disable`.
    pub enabled: Option<bool>,
}

pub(super) fn auto_sw_sync(system: &ConfigLine) -> Vec<AutoSwSync> {
    args_of(system, "auto-sw-sync")
        .into_iter()
        .filter_map(|arg| {
            let words: Vec<&str> = arg.split_whitespace().collect();
            Some(AutoSwSync {
                node: value_after(&words, "node")?,
                enabled: if words.contains(&"enable") {
                    Some(true)
                } else if words.contains(&"disable") {
                    Some(false)
                } else {
                    None
                },
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::system::system;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax page. See the README "Sources".
    #[test]
    fn extracts_auto_sw_sync_per_node() {
        let nodes = system(&juniper::parse_braces(
            "system {\n    auto-sw-sync node re0 enable;\n    auto-sw-sync node re1 disable;\n}\n",
        ))
        .unwrap()
        .auto_sw_sync;
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].node, "re0");
        assert_eq!(nodes[0].enabled, Some(true));
        assert_eq!(nodes[1].node, "re1");
        assert_eq!(nodes[1].enabled, Some(false));
    }

    #[test]
    fn no_auto_sw_sync_is_empty() {
        let system = system(&juniper::parse_braces("system {\n    host-name pe1;\n}\n")).unwrap();
        assert!(system.auto_sw_sync.is_empty());
    }
}
