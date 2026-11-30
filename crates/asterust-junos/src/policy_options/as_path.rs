//! `as-path`
//! `policy-options { as-path <name> <regular-expression>; }`.
//!
//! # See also
//!
//! - [as-path (Policy Options)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/as-path-edit-policy-options.html)

use crate::{has_leaf, split_name, unquote};
use asterust::config::ConfigLine;

/// An `as-path <name> <regular-expression>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AsPath {
    pub name: String,
    pub regex: String,
    /// `dynamic-db`: the path is read from the dynamic database.
    pub dynamic_db: bool,
}

pub(super) fn parse_as_path(line: &ConfigLine) -> Option<AsPath> {
    let (name, regex) = split_name(line.arg("as-path")?);
    Some(AsPath {
        name: name.to_string(),
        regex: unquote(regex).to_string(),
        dynamic_db: has_leaf(line, "dynamic-db"),
    })
}
