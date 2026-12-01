//! `probe`
//! `services { rpm { probe <owner> { test <name> { ... } } } }`.
//!
//! The real-time performance monitoring probes of Junos OS. Junos OS Evolved configures them under `services
//! monitoring rpm`, which is not read here.
//!
//! # See also
//!
//! - [probe](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/probe-edit-services.html)
//! - [delegate-probes](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/delegate-probes-edit-services.html)
//! - [Configuring RPM Probes on MX Series Routers and EX Series Switches](https://networkingdocs.hpe.com/documentation/us/en/software/junos/flow-monitoring/topics/task/rpm-probes-configuring.html), for the statements and their values
//! - [Examples: Configuring Real-Time Performance Monitoring on MX, M, T and PTX Series Routers](https://networkingdocs.hpe.com/documentation/us/en/software/junos/flow-monitoring/topics/example/real-time-performance-monitoring-configuring.html), for the examples behind the tests

mod rpm_scale;
mod test;

pub use rpm_scale::{RpmScale, RpmScaleAddresses, RpmScaleDestination};
pub use test::{RpmTarget, RpmTest, RpmThresholds};

use crate::{has_leaf, named_children};
use asterust::config::ConfigLine;
use test::parse_test;

/// A `probe <owner>`: its tests.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmProbe {
    pub owner: String,
    /// `delegate-probes`: the probes are generated on a multiservices interface.
    pub delegate_probes: bool,
    pub tests: Vec<RpmTest>,
}

pub(super) fn parse_probe(owner: &str, probe: &ConfigLine) -> RpmProbe {
    RpmProbe {
        owner: owner.to_string(),
        delegate_probes: has_leaf(probe, "delegate-probes"),
        tests: named_children(probe, "test")
            .map(|(name, test)| parse_test(name, test))
            .collect(),
    }
}
