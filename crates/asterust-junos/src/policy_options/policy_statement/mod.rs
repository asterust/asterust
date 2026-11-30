//! `policy-statement`
//! `policy-options { policy-statement <name> { ... } }`.
//!
//! # See also
//!
//! - [policy-statement](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/policy-statement-edit-policy-options.html)

mod term;

pub use term::{
    CommunityAction, CommunityOperation, PolicyAction, PolicyActions, PolicyConditions, PolicyPrefixSegment,
    PolicySrv6Action, PolicyTerm, RouteFilter, ValidationDatabaseInstance, ValidationDatabaseMatch,
};

use super::defaults::{parse_defaults, PolicyDefaults};
use crate::{active_children, has_leaf, named_children};
use asterust::config::ConfigLine;
use term::parse_term;

/// A `policy-statement <name>`. An unnamed term is placed last.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PolicyStatement {
    pub name: String,
    pub terms: Vec<PolicyTerm>,
    /// The statement's own `defaults`.
    pub defaults: Option<PolicyDefaults>,
    /// `dynamic-db`: the policy is read from the dynamic database.
    pub dynamic_db: bool,
}

pub(super) fn parse_policy(name: &str, line: &ConfigLine) -> PolicyStatement {
    let mut terms: Vec<PolicyTerm> = named_children(line, "term")
        .map(|(term_name, term)| parse_term(Some(term_name), term))
        .collect();
    let has_unnamed_term = active_children(line).any(|c| {
        ["from", "to", "then"]
            .iter()
            .any(|k| c.text == *k || c.arg(k).is_some())
    });
    if has_unnamed_term {
        terms.push(parse_term(None, line));
    }
    PolicyStatement {
        name: name.to_string(),
        terms,
        defaults: parse_defaults(line),
        dynamic_db: has_leaf(line, "dynamic-db"),
    }
}
