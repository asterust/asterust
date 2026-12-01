//! `layer2-policer`
//! `interfaces { <name> { layer2-policer { ... } } }`.
//!
//! # See also
//!
//! - [layer2-policer (EX)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/layer2-policer-edit-interfaces-ni.html)
//! - [layer2-policer (Hierarchical Policer)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/layer2-policer-edit-interfaces-ge-or-xe.html)

use crate::arg_of;
use asterust::config::ConfigLine;

/// The policers applied to an interface by `layer2-policer`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Layer2Policer {
    pub input_policer: Option<String>,
    pub input_three_color: Option<String>,
    pub output_policer: Option<String>,
    pub output_three_color: Option<String>,
    pub input_hierarchical_policer: Option<String>,
}

pub(super) fn parse_layer2_policer(policer: &ConfigLine) -> Layer2Policer {
    let value = |keyword| arg_of(policer, keyword).map(str::to_string);
    Layer2Policer {
        input_policer: value("input-policer"),
        input_three_color: value("input-three-color"),
        output_policer: value("output-policer"),
        output_three_color: value("output-three-color"),
        input_hierarchical_policer: value("input-hierarchical-policer"),
    }
}
