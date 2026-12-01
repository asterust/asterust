//! `sglimit`, `register-limit` and `group-rp-mapping`
//! `protocols { pim { sglimit { ... } rp { register-limit { ... } group-rp-mapping { ... } } } }`.
//!
//! # See also
//!
//! - [sglimit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/sglimit-edit-protocols-pim.html)
//! - [register-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/register-limit-edit-protocols-pim.html)
//! - [group-rp-mapping](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/group-rp-mapping-edit-protocols-pim.html)

use crate::{arg_of, named_children};
use asterust::config::ConfigLine;

/// The limits of `family (inet | inet6)` inside `sglimit`, `register-limit` or `group-rp-mapping`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimLimitsFamily {
    pub family: String,
    pub maximum: Option<String>,
    pub threshold: Option<String>,
    pub log_interval: Option<String>,
}

/// The limits of `sglimit`, `register-limit` or `group-rp-mapping`: the ones written directly under the statement and
/// those of each `family`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PimLimits {
    pub maximum: Option<String>,
    /// Percentage of `maximum` at which a warning is logged.
    pub threshold: Option<String>,
    /// Seconds between log messages.
    pub log_interval: Option<String>,
    pub families: Vec<PimLimitsFamily>,
}

pub(super) fn parse_limits(limits: &ConfigLine) -> PimLimits {
    PimLimits {
        maximum: arg_of(limits, "maximum").map(str::to_string),
        threshold: arg_of(limits, "threshold").map(str::to_string),
        log_interval: arg_of(limits, "log-interval").map(str::to_string),
        families: named_children(limits, "family")
            .map(|(family, entry)| PimLimitsFamily {
                family: family.to_string(),
                maximum: arg_of(entry, "maximum").map(str::to_string),
                threshold: arg_of(entry, "threshold").map(str::to_string),
                log_interval: arg_of(entry, "log-interval").map(str::to_string),
            })
            .collect(),
    }
}
