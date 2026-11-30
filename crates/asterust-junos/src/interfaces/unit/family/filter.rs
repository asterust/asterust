//! `filter`
//! `interfaces { <name> { unit <n> { family <name> { filter { ... } } } } }`.
//!
//! # See also
//!
//! - [filter (Applying to a Logical Interface)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/filter-edit-interfaces-unit-family.html)

use crate::{arg_of, args_of, child_block, list_values};
use asterust::config::ConfigLine;

/// The firewall filters applied to a family.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FamilyFilter {
    pub group: Option<String>,
    pub input: Option<String>,
    pub output: Option<String>,
    pub input_list: Vec<String>,
    pub output_list: Vec<String>,
}

pub(super) fn parse_filter(family: &ConfigLine) -> Option<FamilyFilter> {
    let block = child_block(family, "filter");
    // The older `filter input <name>;` and `filter output <name>;` form.
    let inline = args_of(family, "filter");
    if block.is_none() && inline.is_empty() {
        return None;
    }
    let mut filter = FamilyFilter::default();
    if let Some(block) = block {
        let list = |keyword: &str| args_of(block, keyword).into_iter().flat_map(list_values).collect();
        filter = FamilyFilter {
            group: arg_of(block, "group").map(str::to_string),
            input: arg_of(block, "input").map(str::to_string),
            output: arg_of(block, "output").map(str::to_string),
            input_list: list("input-list"),
            output_list: list("output-list"),
        };
    }
    for statement in inline {
        let (direction, name) = statement.split_once(' ').unwrap_or((statement, ""));
        match direction {
            "input" => filter.input = Some(name.trim().to_string()),
            "output" => filter.output = Some(name.trim().to_string()),
            _ => {}
        }
    }
    Some(filter)
}
