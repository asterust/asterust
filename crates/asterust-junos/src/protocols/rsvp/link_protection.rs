//! `link-protection`
//! `protocols { rsvp { interface <name> { link-protection { bypass <name> { ... } } } } }`.
//!
//! # See also
//!
//! - [link-protection (RSVP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/link-protection-edit-protocols-rsvp.html)
//! - [bypass (Signaled LSP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bypass-edit-protocols-rsvp.html)
//! - [admin-group](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/admin-group-edit-protocols-rsvp.html)
//! - [class-of-service (Protocols RSVP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/class-of-service-edit-protocols-rsvp.html)
//! - [priority (Protocols RSVP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/priority-edit-protocols-rsvp.html)
//! - [no-cspf (Protocols RSVP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-cspf-edit-protocols-rsvp.html)

use crate::protocols::mpls::MplsAdminGroupConstraints;
use crate::{active_children, arg_of, args_of, child_block, first_word, has_leaf, list_values, named_children};
use asterust::config::ConfigLine;

/// A `bypass <name>` LSP of a protected RSVP interface. The per-class-type `bandwidth` block is not extracted.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RsvpBypass {
    pub name: String,
    /// Bits per second, as written.
    pub bandwidth: Option<String>,
    pub description: Option<String>,
    pub class_of_service: Option<String>,
    pub hop_limit: Option<String>,
    pub no_cspf: bool,
    /// Each `path <address> [strict | loose]`, as written.
    pub path: Vec<String>,
    /// `<setup> <reservation>`, as written.
    pub priority: Option<String>,
    /// The merge point address.
    pub to: Option<String>,
    pub subscription: Option<String>,
}

/// The `link-protection` block of an RSVP interface. A bare `link-protection;` leaves every option unset.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RsvpLinkProtection {
    pub disable: bool,
    pub admin_group: MplsAdminGroupConstraints,
    /// Bits per second, as written.
    pub bandwidth: Option<String>,
    pub class_of_service: Option<String>,
    pub hop_limit: Option<String>,
    pub max_bypasses: Option<String>,
    pub no_cspf: bool,
    pub no_node_protection: bool,
    /// Seconds.
    pub optimize_timer: Option<String>,
    /// Each `path <address> [strict | loose]`, as written.
    pub path: Vec<String>,
    /// `<setup> <reservation>`, as written.
    pub priority: Option<String>,
    pub subscription: Option<String>,
    pub bypasses: Vec<RsvpBypass>,
}

pub(super) fn parse_link_protection(interface: &ConfigLine) -> Option<RsvpLinkProtection> {
    let block = child_block(interface, "link-protection")?;
    let field = |keyword: &str| arg_of(block, keyword).map(str::to_string);
    Some(RsvpLinkProtection {
        disable: has_leaf(block, "disable"),
        admin_group: parse_admin_group(block),
        bandwidth: field("bandwidth"),
        class_of_service: field("class-of-service"),
        hop_limit: field("hop-limit"),
        max_bypasses: field("max-bypasses"),
        no_cspf: has_leaf(block, "no-cspf"),
        no_node_protection: has_leaf(block, "no-node-protection"),
        optimize_timer: field("optimize-timer"),
        path: args_of(block, "path").into_iter().map(str::to_string).collect(),
        priority: field("priority"),
        subscription: field("subscription"),
        bypasses: named_children(block, "bypass")
            .map(|(name, bypass)| parse_bypass(name, bypass))
            .collect(),
    })
}

fn parse_bypass(name: &str, bypass: &ConfigLine) -> RsvpBypass {
    let field = |keyword: &str| arg_of(bypass, keyword).map(str::to_string);
    RsvpBypass {
        name: name.to_string(),
        bandwidth: active_children(bypass)
            .find_map(|c| c.arg("bandwidth"))
            .and_then(first_word)
            .map(str::to_string),
        description: field("description"),
        class_of_service: field("class-of-service"),
        hop_limit: field("hop-limit"),
        no_cspf: has_leaf(bypass, "no-cspf"),
        path: args_of(bypass, "path").into_iter().map(str::to_string).collect(),
        priority: field("priority"),
        to: field("to"),
        subscription: field("subscription"),
    }
}

fn parse_admin_group(block: &ConfigLine) -> MplsAdminGroupConstraints {
    let Some(groups) = child_block(block, "admin-group") else {
        return MplsAdminGroupConstraints::default();
    };
    let list = |keyword: &str| -> Vec<String> { args_of(groups, keyword).into_iter().flat_map(list_values).collect() };
    MplsAdminGroupConstraints {
        exclude: list("exclude"),
        include_all: list("include-all"),
        include_any: list("include-any"),
    }
}
