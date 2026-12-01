//! `test`
//! `services { rpm { probe <owner> { test <name> { ... } } } }`.
//!
//! # See also
//!
//! - [data-fill](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/data-fill-edit-services.html)
//! - [data-size](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/data-size-edit-services.html)
//! - [destination-interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/destination-interface-edit-services.html)
//! - [destination-port (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/destination-port-edit-services-rpm.html)
//! - [dscp-code-points (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dscp-code-point-edit-services.html)
//! - [hardware-timestamp](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/hardware-timestamp-edit-services.html)
//! - [history-size](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/history-size-edit-services.html)
//! - [inet6-options](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/inet6-options-edit-services-rpm.html)
//! - [moving-average-size](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/moving-average-size-edit-services.html)
//! - [next-hop](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/next-hop-edit-services-rpm.html)
//! - [one-way-hardware-timestamp](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/one-way-hardware-timestamp-edit-services.html)
//! - [probe-count](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/probe-count-edit-services.html)
//! - [probe-interval](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/probe-interval-edit-services.html)
//! - [probe-type](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/probe-type-edit-services.html)
//! - [routing-instance (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/routing-instance-edit-services-rpm.html)
//! - [source-address (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/source-address-edit-services-rpm.html)
//! - [target](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/target-services-rpm.html)
//! - [test-interval](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-interval-edit-services.html)
//! - [thresholds](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/thresholds-edit-services.html)
//! - [traps](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/traps-edit-services.html)
//! - [ttl](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/probe-ttl-edit-services.html)

use super::rpm_scale::{parse_rpm_scale, RpmScale};
use crate::{active_children, arg_of, args_of, child_block, has_leaf, list_values, statement_words, value_after};
use asterust::config::ConfigLine;

/// The `target` of a test.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmTarget {
    /// `address`, `fqdn`, `fqdnv6`, `inet6-address`, `inet6-url` or `url`.
    pub kind: String,
    pub value: String,
}

/// The `thresholds` of a test, written as `thresholds <name> <value>;` lines or as a block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmThresholds {
    /// Microseconds.
    pub egress_time: Option<String>,
    pub ingress_time: Option<String>,
    pub jitter_egress: Option<String>,
    pub jitter_ingress: Option<String>,
    pub jitter_rtt: Option<String>,
    pub rtt: Option<String>,
    pub std_dev_egress: Option<String>,
    pub std_dev_ingress: Option<String>,
    pub std_dev_rtt: Option<String>,
    /// Probe counts.
    pub successive_loss: Option<String>,
    pub total_loss: Option<String>,
}

/// A `test <name>` of a probe.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmTest {
    pub name: String,
    pub data_fill: Option<String>,
    pub data_size: Option<String>,
    pub delegate_probes: bool,
    pub destination_interface: Option<String>,
    pub destination_port: Option<String>,
    /// The DSCP bits or alias of `dscp-code-point` (also written `dscp-code-points`).
    pub dscp_code_points: Option<String>,
    pub hardware_timestamp: bool,
    pub history_size: Option<String>,
    /// `inet6-options source-address`, the IPv6 source address of the probes.
    pub inet6_source_address: Option<String>,
    pub moving_average_size: Option<String>,
    pub next_hop: Option<String>,
    /// `none` or `pfe-timestamp`, from `offload-type`.
    pub offload_type: Option<String>,
    pub one_way_hardware_timestamp: bool,
    pub probe_count: Option<String>,
    pub probe_interval: Option<String>,
    /// e.g. `icmp-ping`, `udp-ping`, `tcp-ping`, `http-get`.
    pub probe_type: Option<String>,
    pub routing_instance: Option<String>,
    pub rpm_scale: Option<RpmScale>,
    pub source_address: Option<String>,
    pub target: Option<RpmTarget>,
    pub test_interval: Option<String>,
    pub thresholds: Option<RpmThresholds>,
    pub traps: Vec<String>,
    pub ttl: Vec<String>,
}

fn words_of<'a>(test: &'a ConfigLine, keyword: &str) -> Vec<&'a str> {
    // `thresholds rtt 10;` may be repeated, and `thresholds { rtt 10; }` is the block form.
    active_children(test)
        .filter(|c| c.text == keyword || c.arg(keyword).is_some())
        .flat_map(|statement| {
            statement
                .text
                .split_whitespace()
                .skip(1)
                .chain(active_children(statement).flat_map(|c| c.text.split_whitespace()))
        })
        .collect()
}

fn parse_thresholds(test: &ConfigLine) -> Option<RpmThresholds> {
    let words = words_of(test, "thresholds");
    let has_statement = active_children(test).any(|c| c.text == "thresholds" || c.arg("thresholds").is_some());
    let get = |name: &str| value_after(&words, name);
    has_statement.then(|| RpmThresholds {
        egress_time: get("egress-time"),
        ingress_time: get("ingress-time"),
        jitter_egress: get("jitter-egress"),
        jitter_ingress: get("jitter-ingress"),
        jitter_rtt: get("jitter-rtt"),
        rtt: get("rtt"),
        std_dev_egress: get("std-dev-egress"),
        std_dev_ingress: get("std-dev-ingress"),
        std_dev_rtt: get("std-dev-rtt"),
        successive_loss: get("successive-loss"),
        total_loss: get("total-loss"),
    })
}

pub(super) fn parse_test(name: &str, test: &ConfigLine) -> RpmTest {
    let field = |keyword: &str| arg_of(test, keyword).map(str::to_string);
    let list = |keyword: &str| -> Vec<String> { args_of(test, keyword).into_iter().flat_map(list_values).collect() };
    RpmTest {
        name: name.to_string(),
        data_fill: field("data-fill"),
        data_size: field("data-size"),
        delegate_probes: has_leaf(test, "delegate-probes"),
        destination_interface: field("destination-interface"),
        destination_port: field("destination-port"),
        dscp_code_points: field("dscp-code-point").or_else(|| field("dscp-code-points")),
        hardware_timestamp: has_leaf(test, "hardware-timestamp"),
        history_size: field("history-size"),
        inet6_source_address: statement_words(test, "inet6-options")
            .and_then(|words| value_after(&words, "source-address")),
        moving_average_size: field("moving-average-size"),
        next_hop: field("next-hop"),
        offload_type: statement_words(test, "offload-type").and_then(|words| words.first().map(|w| w.to_string())),
        one_way_hardware_timestamp: has_leaf(test, "one-way-hardware-timestamp"),
        probe_count: field("probe-count"),
        probe_interval: field("probe-interval"),
        probe_type: field("probe-type"),
        routing_instance: field("routing-instance"),
        rpm_scale: child_block(test, "rpm-scale").map(parse_rpm_scale),
        source_address: field("source-address"),
        target: arg_of(test, "target").and_then(|target| {
            let (kind, value) = target.split_once(char::is_whitespace)?;
            Some(RpmTarget {
                kind: kind.to_string(),
                value: value.trim().to_string(),
            })
        }),
        test_interval: field("test-interval"),
        thresholds: parse_thresholds(test),
        traps: list("traps"),
        ttl: list("ttl"),
    }
}

#[cfg(test)]
mod tests {
    use crate::services::services;
    use asterust::config::juniper;

    // Adapted from the Monitoring, Sampling, and Collection Services Interfaces User Guide, Examples: Configuring
    // Real-Time Performance Monitoring on MX, M, T and PTX Series Routers (the `[edit services rpm]` blocks; the third
    // probe is renamed `probe2`); see the README "Sources".
    #[test]
    fn reads_the_guide_probes() {
        let rpm = services(&juniper::parse_braces(
            r#"
services {
    rpm {
        probe probe1 {
            test test1 {
                dscp-code-points 001111;
                probe-interval 1;
                probe-type icmp-ping;
                target address 172.17.20.182;
                test-interval 20;
                thresholds rtt 10;
                traps rtt-exceeded;
            }
        }
        probe p1 {
            test t1 {
                probe-type icmp-ping;
                target address 10.8.4.1;
                probe-count 10;
                probe-interval 10;
                test-interval 10;
                source-address 10.8.4.2;
                dscp-code-points ef;
                data-size 100;
                destination-interface lt-0/0/0.0;
            }
        }
        probe probe2 {
            test test1 {
                data-size 1024;
                data-fill 0;
                destination-interface ms-1/2/0.10;
                dscp-code-points 001111;
                probe-count 10;
                probe-interval 1;
                probe-type icmp-ping;
                target address 172.17.20.182;
                test-interval 20;
                thresholds rtt 10;
                traps rtt-exceeded;
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .rpm
        .unwrap();
        assert_eq!(rpm.probes.len(), 3);
        let first = &rpm.probes[0];
        assert_eq!(first.owner, "probe1");
        let test = &first.tests[0];
        assert_eq!(test.name, "test1");
        assert_eq!(test.dscp_code_points.as_deref(), Some("001111"));
        assert_eq!(test.probe_interval.as_deref(), Some("1"));
        assert_eq!(test.probe_type.as_deref(), Some("icmp-ping"));
        assert_eq!(test.target.as_ref().unwrap().kind, "address");
        assert_eq!(test.target.as_ref().unwrap().value, "172.17.20.182");
        assert_eq!(test.test_interval.as_deref(), Some("20"));
        assert_eq!(test.thresholds.as_ref().unwrap().rtt.as_deref(), Some("10"));
        assert_eq!(test.traps, ["rtt-exceeded"]);
        let second = &rpm.probes[1].tests[0];
        assert_eq!(second.source_address.as_deref(), Some("10.8.4.2"));
        assert_eq!(second.dscp_code_points.as_deref(), Some("ef"));
        assert_eq!(second.data_size.as_deref(), Some("100"));
        assert_eq!(second.destination_interface.as_deref(), Some("lt-0/0/0.0"));
        assert_eq!(second.probe_count.as_deref(), Some("10"));
        let third = &rpm.probes[2].tests[0];
        assert_eq!(third.data_fill.as_deref(), Some("0"));
        assert_eq!(third.destination_interface.as_deref(), Some("ms-1/2/0.10"));
        assert!(third.thresholds.as_ref().unwrap().total_loss.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_every_test_statement() {
        let rpm = services(&juniper::parse_braces(
            r#"
services {
    rpm {
        probe owner1 {
            delegate-probes;
            test full {
                data-fill abcd;
                data-size 64;
                destination-interface ms-1/2/1.1;
                destination-port 49160;
                dscp-code-point af11;
                hardware-timestamp;
                history-size 100;
                inet6-options {
                    source-address 2001:db8::1;
                }
                moving-average-size 20;
                next-hop 10.0.0.2;
                offload-type pfe-timestamp;
                one-way-hardware-timestamp;
                probe-count 5;
                probe-interval 2;
                probe-type udp-ping-timestamp;
                routing-instance VRF-A;
                source-address 10.0.0.1;
                target url http://example.net/health;
                test-interval 30;
                thresholds {
                    egress-time 100;
                    ingress-time 200;
                    jitter-egress 300;
                    jitter-ingress 400;
                    jitter-rtt 500;
                    rtt 600;
                    std-dev-egress 700;
                    std-dev-ingress 800;
                    std-dev-rtt 900;
                    successive-loss 3;
                    total-loss 4;
                }
                traps [ probe-failure test-failure ];
                ttl [ 5 10 ];
            }
            test v6 {
                target inet6-address 2001:db8::2;
                thresholds rtt 1000;
                thresholds total-loss 2;
                traps test-completion;
                traps rtt-exceeded;
            }
            test bare;
        }
    }
}
"#,
        ))
        .unwrap()
        .rpm
        .unwrap();
        let probe = &rpm.probes[0];
        assert!(probe.delegate_probes);
        assert_eq!(probe.tests.len(), 3);
        let t = &probe.tests[0];
        assert_eq!(t.data_fill.as_deref(), Some("abcd"));
        assert_eq!(t.data_size.as_deref(), Some("64"));
        assert_eq!(t.destination_port.as_deref(), Some("49160"));
        assert_eq!(t.dscp_code_points.as_deref(), Some("af11"));
        assert!(t.hardware_timestamp && t.one_way_hardware_timestamp && !t.delegate_probes);
        assert_eq!(t.history_size.as_deref(), Some("100"));
        assert_eq!(t.inet6_source_address.as_deref(), Some("2001:db8::1"));
        assert_eq!(t.moving_average_size.as_deref(), Some("20"));
        assert_eq!(t.next_hop.as_deref(), Some("10.0.0.2"));
        assert_eq!(t.offload_type.as_deref(), Some("pfe-timestamp"));
        assert_eq!(t.probe_type.as_deref(), Some("udp-ping-timestamp"));
        assert_eq!(t.routing_instance.as_deref(), Some("VRF-A"));
        assert_eq!(t.target.as_ref().unwrap().kind, "url");
        assert_eq!(t.target.as_ref().unwrap().value, "http://example.net/health");
        let th = t.thresholds.as_ref().unwrap();
        assert_eq!(th.egress_time.as_deref(), Some("100"));
        assert_eq!(th.ingress_time.as_deref(), Some("200"));
        assert_eq!(th.jitter_egress.as_deref(), Some("300"));
        assert_eq!(th.jitter_ingress.as_deref(), Some("400"));
        assert_eq!(th.jitter_rtt.as_deref(), Some("500"));
        assert_eq!(th.rtt.as_deref(), Some("600"));
        assert_eq!(th.std_dev_egress.as_deref(), Some("700"));
        assert_eq!(th.std_dev_ingress.as_deref(), Some("800"));
        assert_eq!(th.std_dev_rtt.as_deref(), Some("900"));
        assert_eq!(th.successive_loss.as_deref(), Some("3"));
        assert_eq!(th.total_loss.as_deref(), Some("4"));
        assert_eq!(t.traps, ["probe-failure", "test-failure"]);
        assert_eq!(t.ttl, ["5", "10"]);
        let v6 = &probe.tests[1];
        assert_eq!(v6.target.as_ref().unwrap().kind, "inet6-address");
        let th = v6.thresholds.as_ref().unwrap();
        assert_eq!((th.rtt.as_deref(), th.total_loss.as_deref()), (Some("1000"), Some("2")));
        assert_eq!(v6.traps, ["test-completion", "rtt-exceeded"]);
        let bare = &probe.tests[2];
        assert!(bare.target.is_none() && bare.thresholds.is_none() && bare.rpm_scale.is_none());
        assert!(bare.traps.is_empty() && bare.ttl.is_empty());
    }

    #[test]
    fn reads_rpm_scale() {
        let rpm = services(&juniper::parse_braces(
            r#"
services {
    rpm {
        probe scale {
            test generated {
                rpm-scale {
                    destination {
                        interface ms-1/0/0.1;
                        subunit-cnt 4;
                    }
                    source {
                        address-base 10.1.0.1;
                        count 10;
                        step 1;
                    }
                    source-inet6 {
                        address-base 2001:db8::1;
                        count 5;
                        step 2;
                    }
                    target {
                        address-base 10.2.0.1;
                        count 20;
                        step 3;
                    }
                    target-inet6 {
                        address-base 2001:db8:2::1;
                        count 6;
                        step 4;
                    }
                    tests-count 50;
                }
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .rpm
        .unwrap();
        let scale = rpm.probes[0].tests[0].rpm_scale.as_ref().unwrap();
        let destination = scale.destination.as_ref().unwrap();
        assert_eq!(destination.interface.as_deref(), Some("ms-1/0/0.1"));
        assert_eq!(destination.subunit_cnt.as_deref(), Some("4"));
        let source = scale.source.as_ref().unwrap();
        assert_eq!(source.address_base.as_deref(), Some("10.1.0.1"));
        assert_eq!(
            (source.count.as_deref(), source.step.as_deref()),
            (Some("10"), Some("1"))
        );
        assert_eq!(
            scale.source_inet6.as_ref().unwrap().address_base.as_deref(),
            Some("2001:db8::1")
        );
        assert_eq!(scale.target.as_ref().unwrap().count.as_deref(), Some("20"));
        assert_eq!(scale.target_inet6.as_ref().unwrap().step.as_deref(), Some("4"));
        assert_eq!(scale.tests_count.as_deref(), Some("50"));
    }
}
