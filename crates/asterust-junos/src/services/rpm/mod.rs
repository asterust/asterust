//! `rpm`
//! `services { rpm { ... } }`.
//!
//! `bgp`, `probe`, `probe-limit`, `probe-server`, `traceoptions` and `twamp` are read.
//!
//! # See also
//!
//! - [probe-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/probe-limit-edit-services.html)
//! - [traceoptions (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/traceoptions-edit-services-rpm.html)
//! - [rpm (Services)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rpm-bgp-edit-services.html)

mod bgp;
mod probe;
mod probe_server;
pub mod twamp;

pub use bgp::{RpmBgp, RpmBgpLogicalSystem};
pub use probe::{RpmProbe, RpmScale, RpmScaleAddresses, RpmScaleDestination, RpmTarget, RpmTest, RpmThresholds};
pub use probe_server::{RpmProbeServer, RpmProbeServerProtocol};
pub use twamp::Twamp;

use crate::protocols::traceoptions::{parse_traceoptions, Traceoptions};
use crate::{arg_of, child_block, named_children};
use asterust::config::ConfigLine;
use bgp::parse_bgp;
use probe::parse_probe;
use probe_server::parse_probe_server;
use twamp::parse_twamp;

/// The `services rpm` configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Rpm {
    pub bgp: Option<RpmBgp>,
    pub probes: Vec<RpmProbe>,
    /// The maximum number of concurrent probes.
    pub probe_limit: Option<String>,
    pub probe_server: Option<RpmProbeServer>,
    pub traceoptions: Option<Traceoptions>,
    pub twamp: Option<Twamp>,
}

pub(super) fn parse_rpm(line: &ConfigLine) -> Rpm {
    Rpm {
        bgp: child_block(line, "bgp").map(parse_bgp),
        probes: named_children(line, "probe")
            .map(|(owner, probe)| parse_probe(owner, probe))
            .collect(),
        probe_limit: arg_of(line, "probe-limit").map(str::to_string),
        probe_server: child_block(line, "probe-server").map(parse_probe_server),
        traceoptions: parse_traceoptions(line),
        twamp: child_block(line, "twamp").map(parse_twamp),
    }
}
