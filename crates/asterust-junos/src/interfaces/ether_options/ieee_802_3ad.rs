//! `802.3ad`
//! `interfaces { <name> { ether-options { 802.3ad { ... } } } }`.
//!
//! # See also
//!
//! - [link-protection-sub-group (802.3ad)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/link-protection-sub-group-edit-interfaces-ether-options-8023ad.html)
//! - [802.3ad](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/802.3ad-edit-interfaces.html)
//! - [lacp (IEEE 802.1AX) (MX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/lacp-edit-interfaces-802.3ad.html)

use crate::{active_children, arg_of, child_block, statement_words, value_after};
use asterust::config::ConfigLine;

/// The `802.3ad` statement that makes an interface a member of an aggregated Ethernet bundle.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Ieee8023ad {
    /// The bundle, e.g. `"ae0"`.
    pub aggregated_interface: Option<String>,
    /// `primary` or `backup`, for link protection.
    pub role: Option<String>,
    pub link_index: Option<String>,
    pub distribution_list: Option<String>,
    /// From `lacp { port-priority ...; }`.
    pub lacp_port_priority: Option<String>,
    pub link_protection_sub_group: Option<String>,
}

/// The `802.3ad` statement of `options`, written `802.3ad ae0;`, `802.3ad ae0 { ... }` or `802.3ad
/// { ae0; ... }`.
pub(super) fn parse_ieee_802_3ad(options: &ConfigLine) -> Option<Ieee8023ad> {
    let statement = active_children(options).find(|c| c.text == "802.3ad" || c.arg("802.3ad").is_some())?;
    let words = statement_words(options, "802.3ad")?;
    Some(Ieee8023ad {
        aggregated_interface: words.iter().find(|w| w.starts_with("ae")).map(|w| w.to_string()),
        role: words
            .iter()
            .find(|w| matches!(**w, "primary" | "backup"))
            .map(|w| w.to_string()),
        link_protection_sub_group: value_after(&words, "link-protection-sub-group"),
        link_index: value_after(&words, "link-index"),
        distribution_list: value_after(&words, "distribution-list"),
        lacp_port_priority: child_block(statement, "lacp")
            .and_then(|lacp| arg_of(lacp, "port-priority"))
            .map(str::to_string),
    })
}
