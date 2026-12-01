//! `rfc2544-benchmarking`
//! `services { rpm { rfc2544-benchmarking { profiles { ... } tests { ... } } } }`.
//!
//! The RFC 2544 benchmarking tests of Junos OS (ACX Series and SRX300 and SRX550HM). Junos OS Evolved configures them
//! under `services monitoring rfc2544`, which is not read here.
//!
//! # See also
//!
//! - [rfc2544-benchmarking](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rfc2544-benchmarking-edit-services-rpm.html)
//! - [profiles](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/profiles-edit-services-rpm-rfc2544-benchmarking.html)
//! - [test-profile](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-profile-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [test-type](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-type-edit-services-rpm-rfc2544-benchmarking-profiles.html)
//! - [packet-size](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/packet-size-edit-services-rpm-rfc2544-benchmarking-profiles.html)
//! - [step-percent](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/step-percent-edit-services-rpm-rfc2544-benchmarking-profiles.html)
//! - [bandwidth-kbps](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bandwidth-edit-services-rpm-rfc2544-benchmarking-profiles.html)
//! - [tests](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/tests-edit-services-rpm-rfc2544-benchmarking.html)
//! - [Example: Configure an RFC 2544-Based Benchmarking Test for Layer 3 IPv4 Services](https://networkingdocs.hpe.com/documentation/us/en/software/junos/flow-monitoring/topics/example/services-rpm-rfc2544-benchmarking-test-layer-3-ipv4-service.html), for the first example behind the tests
//! - [Example: Configuring an RFC 2544-Based Benchmarking Test for NNI Direction of Ethernet Pseudowires](https://networkingdocs.hpe.com/documentation/us/en/software/junos/flow-monitoring/topics/example/services-rpm-rfc2544-benchmarking-test-nni-ethernet-pseudowire.html), for the second

mod test;

pub use test::RpmRfc2544Test;

use crate::{arg_of, child_block, named_children};
use asterust::config::ConfigLine;
use test::parse_test;

/// A `test-profile <name>` of `profiles`: the kind of test and its frame sizes and rates.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmRfc2544Profile {
    pub name: String,
    /// `throughput`, `latency`, `frame-loss` or `back-back-frames`.
    pub test_type: Option<String>,
    /// Bytes.
    pub packet_size: Option<String>,
    pub step_percent: Option<String>,
    /// The theoretical maximum bandwidth of the test.
    pub bandwidth_kbps: Option<String>,
    /// A number followed by `h`, `m` or `s`, as in the guide's `test-duration 20m`.
    pub test_duration: Option<String>,
}

/// The `services rpm rfc2544-benchmarking` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmRfc2544 {
    pub profiles: Vec<RpmRfc2544Profile>,
    pub tests: Vec<RpmRfc2544Test>,
}

pub(super) fn parse_rfc2544(rfc: &ConfigLine) -> RpmRfc2544 {
    RpmRfc2544 {
        profiles: child_block(rfc, "profiles")
            .map(|profiles| {
                named_children(profiles, "test-profile")
                    .map(|(name, profile)| {
                        let field = |keyword: &str| arg_of(profile, keyword).map(str::to_string);
                        RpmRfc2544Profile {
                            name: name.to_string(),
                            test_type: field("test-type"),
                            packet_size: field("packet-size"),
                            step_percent: field("step-percent"),
                            bandwidth_kbps: field("bandwidth-kbps"),
                            test_duration: field("test-duration"),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default(),
        tests: child_block(rfc, "tests")
            .map(|tests| {
                named_children(tests, "test-name")
                    .map(|(name, test)| parse_test(name, test))
                    .collect()
            })
            .unwrap_or_default(),
    }
}
