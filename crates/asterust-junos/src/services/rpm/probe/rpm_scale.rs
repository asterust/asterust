//! `rpm-scale`
//! `services { rpm { probe <owner> { test <name> { rpm-scale { ... } } } } }`.
//!
//! # See also
//!
//! - [rpm-scale](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rpm-scale-edit-services.html)

use crate::{arg_of, child_block};
use asterust::config::ConfigLine;

/// The `destination` of `rpm-scale`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmScaleDestination {
    /// `interface <name>.<unit>`: the services interface, and the unit of the first test.
    pub interface: Option<String>,
    pub subunit_cnt: Option<String>,
}

/// A `source`, `source-inet6`, `target` or `target-inet6` of `rpm-scale`: the addresses the tests are generated from.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmScaleAddresses {
    pub address_base: Option<String>,
    pub count: Option<String>,
    pub step: Option<String>,
}

/// The `rpm-scale` statement, which generates many tests from one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmScale {
    pub destination: Option<RpmScaleDestination>,
    pub source: Option<RpmScaleAddresses>,
    pub source_inet6: Option<RpmScaleAddresses>,
    pub target: Option<RpmScaleAddresses>,
    pub target_inet6: Option<RpmScaleAddresses>,
    pub tests_count: Option<String>,
}

fn addresses(scale: &ConfigLine, name: &str) -> Option<RpmScaleAddresses> {
    child_block(scale, name).map(|block| RpmScaleAddresses {
        address_base: arg_of(block, "address-base").map(str::to_string),
        count: arg_of(block, "count").map(str::to_string),
        step: arg_of(block, "step").map(str::to_string),
    })
}

pub(super) fn parse_rpm_scale(scale: &ConfigLine) -> RpmScale {
    RpmScale {
        destination: child_block(scale, "destination").map(|destination| RpmScaleDestination {
            interface: arg_of(destination, "interface").map(str::to_string),
            subunit_cnt: arg_of(destination, "subunit-cnt").map(str::to_string),
        }),
        source: addresses(scale, "source"),
        source_inet6: addresses(scale, "source-inet6"),
        target: addresses(scale, "target"),
        target_inet6: addresses(scale, "target-inet6"),
        tests_count: arg_of(scale, "tests-count").map(str::to_string),
    }
}
