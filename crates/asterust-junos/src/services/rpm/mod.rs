//! `rpm`
//! `services { rpm { ... } }`.
//!
//! `probe` and `twamp` are read.
//!
//! # See also
//!
//! - [`[edit services rpm]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-services-rpm.html)

mod probe;
pub mod twamp;

pub use probe::{RpmProbe, RpmScale, RpmScaleAddresses, RpmScaleDestination, RpmTarget, RpmTest, RpmThresholds};
pub use twamp::Twamp;

use crate::{child_block, named_children};
use asterust::config::ConfigLine;
use probe::parse_probe;
use twamp::parse_twamp;

/// The `services rpm` configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Rpm {
    pub probes: Vec<RpmProbe>,
    pub twamp: Option<Twamp>,
}

pub(super) fn parse_rpm(line: &ConfigLine) -> Rpm {
    Rpm {
        probes: named_children(line, "probe")
            .map(|(owner, probe)| parse_probe(owner, probe))
            .collect(),
        twamp: child_block(line, "twamp").map(parse_twamp),
    }
}
