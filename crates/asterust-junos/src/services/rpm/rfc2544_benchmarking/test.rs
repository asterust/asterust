//! `test-name`
//! `services { rpm { rfc2544-benchmarking { tests { test-name <name> { ... } } } } }`.
//!
//! # See also
//!
//! - [test-name](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-name-edit-services-rpm-rfc2544-benchmarking.html)
//! - [destination-ipv4-address](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/destination-ipv4-address-edit-services-rpm-rfc2544-benchmarking.html)
//! - [destination-mac-address](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/destination-mac-address-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [destination-udp-port](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/destination-udp-port-edit-services-rpm-rfc2544-benchmarking.html)
//! - [direction](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/direction-edit-services-rpm-rfc2544-benchmarking.html)
//! - [disable-signature-check](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/disable-signature-check-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [dscp-code-points](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dscp-code-points-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [family](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/family-edit-services-rpm-rfc2544-benchmarking.html)
//! - [forwarding-class](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/forwarding-class-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [halt-on-prefix-down](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/halt-on-prefix-down-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [in-service](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/in-service-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [ip-swap](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ip-swap-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [ivlan-cfi](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ivlan-cfi-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [ivlan-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ivlan-id-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [ivlan-priority](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ivlan-priority-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [mode](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mode-edit-services-rpm-rfc2544-benchmarking.html)
//! - [outer-tag-protocol-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/outer-tag-protocol-id-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [ovlan-cfi](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ovlan-cfi-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [ovlan-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ovlan-id-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [ovlan-priority](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ovlan-priority-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [packet-loss-priority](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/packet-loss-priority-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [receive-failure-threshold](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/receive-failure-threshold-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [reflect-etype](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/reflect-etype-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [reflect-mode](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/reflect-mode-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [service-type](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/service-type-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [skip-arp-iteration](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/skip-arp-iteration-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [source-ipv4-address](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/source-ipv4-address-edit-services-rpm-rfc2544-benchmarking.html)
//! - [source-mac-address](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/source-mac-address-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [source-udp-port](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/source-udp-port-edit-services-rpm-rfc2544-benchmarking.html)
//! - [test-finish-wait-duration](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-finish-wait-duration-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [test-interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-interface-edit-services-rpm-rfc2544-benchmarking.html)
//! - [test-iterator-duration](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-iterator-duration-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [test-iterator-pass-threshold](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-iterator-pass-threshold-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [test-profile](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/test-profile-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [timestamp-format](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/timestamp-format-edit-services-rpm-rfc2544-benchmarking-tests.html)
//! - [transmit-failure-threshold](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/transmit-failure-threshold-edit-services-rpm-rfc2544-benchmark-tests.html)
//! - [udp-tcp-port-swap](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/udp-tcp-port-swap-edit-services-rpm-rfc2544-benchmarking-tests.html)

use crate::{arg_of, has_leaf};
use asterust::config::ConfigLine;

/// A `test-name <name>` of `tests`. Values are kept as written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmRfc2544Test {
    pub name: String,
    /// `test-interface`, also written `interface` in the guide's output.
    pub test_interface: Option<String>,
    pub destination_ipv4_address: Option<String>,
    pub destination_mac_address: Option<String>,
    pub destination_udp_port: Option<String>,
    /// `egress` or `ingress` (CLI Reference); the guide writes `uni` and `nni`.
    pub direction: Option<String>,
    pub dscp_code_points: Option<String>,
    /// `bridge`, `ccc`, `ethernet-switching`, `inet` or `vpls`.
    pub family: Option<String>,
    pub forwarding_class: Option<String>,
    pub ivlan_cfi: Option<String>,
    pub ivlan_id: Option<String>,
    pub ivlan_priority: Option<String>,
    /// `initiate-and-terminate` or `reflect`.
    pub mode: Option<String>,
    pub outer_tag_protocol_id: Option<String>,
    pub ovlan_cfi: Option<String>,
    pub ovlan_id: Option<String>,
    pub ovlan_priority: Option<String>,
    /// `high`, `low` or `medium-high`.
    pub packet_loss_priority: Option<String>,
    pub receive_failure_threshold: Option<String>,
    pub reflect_etype: Option<String>,
    /// `mac-rewrite`, `mac-swap` or `no-mac-swap`.
    pub reflect_mode: Option<String>,
    pub reflector_port: Option<String>,
    /// `elan` or `eline`.
    pub service_type: Option<String>,
    pub source_ipv4_address: Option<String>,
    pub source_mac_address: Option<String>,
    pub source_udp_port: Option<String>,
    pub test_finish_wait_duration: Option<String>,
    pub test_iterator_duration: Option<String>,
    pub test_iterator_pass_threshold: Option<String>,
    /// The `profiles` entry the test uses; not needed in `reflect` mode.
    pub test_profile: Option<String>,
    /// `microseconds` or `nanoseconds`.
    pub timestamp_format: Option<String>,
    pub transmit_failure_threshold: Option<String>,
    pub vlan_cfi: Option<String>,
    pub vlan_id: Option<String>,
    pub vlan_priority: Option<String>,
    pub disable_signature_check: bool,
    pub halt_on_prefix_down: bool,
    pub in_service: bool,
    pub ip_swap: bool,
    pub skip_arp_iteration: bool,
    pub udp_tcp_port_swap: bool,
}

pub(super) fn parse_test(name: &str, test: &ConfigLine) -> RpmRfc2544Test {
    let field = |keyword: &str| arg_of(test, keyword).map(str::to_string);
    RpmRfc2544Test {
        name: name.to_string(),
        test_interface: field("test-interface").or_else(|| field("interface")),
        destination_ipv4_address: field("destination-ipv4-address"),
        destination_mac_address: field("destination-mac-address"),
        destination_udp_port: field("destination-udp-port"),
        direction: field("direction"),
        dscp_code_points: field("dscp-code-points"),
        family: field("family"),
        forwarding_class: field("forwarding-class"),
        ivlan_cfi: field("ivlan-cfi"),
        ivlan_id: field("ivlan-id"),
        ivlan_priority: field("ivlan-priority"),
        mode: field("mode"),
        outer_tag_protocol_id: field("outer-tag-protocol-id"),
        ovlan_cfi: field("ovlan-cfi"),
        ovlan_id: field("ovlan-id"),
        ovlan_priority: field("ovlan-priority"),
        packet_loss_priority: field("packet-loss-priority"),
        receive_failure_threshold: field("receive-failure-threshold"),
        reflect_etype: field("reflect-etype"),
        reflect_mode: field("reflect-mode"),
        reflector_port: field("reflector-port"),
        service_type: field("service-type"),
        source_ipv4_address: field("source-ipv4-address"),
        source_mac_address: field("source-mac-address"),
        source_udp_port: field("source-udp-port"),
        test_finish_wait_duration: field("test-finish-wait-duration"),
        test_iterator_duration: field("test-iterator-duration"),
        test_iterator_pass_threshold: field("test-iterator-pass-threshold"),
        test_profile: field("test-profile"),
        timestamp_format: field("timestamp-format"),
        transmit_failure_threshold: field("transmit-failure-threshold"),
        vlan_cfi: field("vlan-cfi"),
        vlan_id: field("vlan-id"),
        vlan_priority: field("vlan-priority"),
        disable_signature_check: has_leaf(test, "disable-signature-check"),
        halt_on_prefix_down: has_leaf(test, "halt-on-prefix-down"),
        in_service: has_leaf(test, "in-service"),
        ip_swap: has_leaf(test, "ip-swap"),
        skip_arp_iteration: has_leaf(test, "skip-arp-iteration"),
        udp_tcp_port_swap: has_leaf(test, "udp-tcp-port-swap"),
    }
}

#[cfg(test)]
mod tests {
    use crate::services::services;
    use asterust::config::juniper;

    fn rfc2544(body: &str) -> super::super::RpmRfc2544 {
        let text =
            format!("services {{\n    rpm {{\n        rfc2544-benchmarking {{\n{body}\n        }}\n    }}\n}}\n");
        services(&juniper::parse_braces(&text))
            .unwrap()
            .rpm
            .unwrap()
            .rfc2544_benchmarking
            .unwrap()
    }

    // Adapted from the Monitoring, Sampling, and Collection Services Interfaces User Guide, Example: Configure an
    // RFC 2544-Based Benchmarking Test for Layer 3 IPv4 Services (the `[edit services rpm]` blocks of Router A and
    // Router B, with the missing semicolons added); see the README "Sources".
    #[test]
    fn reads_the_guide_ipv4_initiator_and_reflector() {
        let initiator = rfc2544(
            r#"
profiles {
    test-profile throughput {
        test-type throughput;
        packet-size 64;
        bandwidth-kbps 1000;
    }
}
tests {
    test-name test1 {
        test-profile throughput;
        interface ge-0/0/0.0;
        mode initiate-and-terminate;
        family inet;
        destination-ipv4-address 192.0.2.2;
        destination-udp-port 4001;
        source-ipv4-address 192.0.2.1;
    }
}
"#,
        );
        let profile = &initiator.profiles[0];
        assert_eq!(profile.name, "throughput");
        assert_eq!(profile.test_type.as_deref(), Some("throughput"));
        assert_eq!(profile.packet_size.as_deref(), Some("64"));
        assert_eq!(profile.bandwidth_kbps.as_deref(), Some("1000"));
        assert_eq!(profile.step_percent, None);
        let test = &initiator.tests[0];
        assert_eq!(test.name, "test1");
        assert_eq!(test.test_profile.as_deref(), Some("throughput"));
        assert_eq!(test.test_interface.as_deref(), Some("ge-0/0/0.0"));
        assert_eq!(test.mode.as_deref(), Some("initiate-and-terminate"));
        assert_eq!(test.family.as_deref(), Some("inet"));
        assert_eq!(test.destination_ipv4_address.as_deref(), Some("192.0.2.2"));
        assert_eq!(test.destination_udp_port.as_deref(), Some("4001"));
        assert_eq!(test.source_ipv4_address.as_deref(), Some("192.0.2.1"));

        let reflector = rfc2544(
            r#"
tests {
    test-name test1 {
        test-interface ge-0/0/4.0;
        mode reflect;
        family inet;
        destination-ipv4-address 192.0.2.2;
        destination-udp-port 4001;
        source-ipv4-address 192.0.2.1;
    }
}
"#,
        );
        assert!(reflector.profiles.is_empty());
        let test = &reflector.tests[0];
        assert_eq!(test.test_interface.as_deref(), Some("ge-0/0/4.0"));
        assert_eq!(test.mode.as_deref(), Some("reflect"));
        assert!(test.test_profile.is_none());
    }

    // Adapted from the same guide, Example: Configuring an RFC 2544-Based Benchmarking Test for NNI Direction of Ethernet
    // Pseudowires (the Router A and Router B blocks; the reflector port is from the CLI Quick Configuration).
    #[test]
    fn reads_the_guide_nni_pseudowire() {
        let initiator = rfc2544(
            r#"
profiles {
    test-profile throughput {
        test-type throughput;
        packet-size 64;
        test-duration 20m;
        bandwidth-kbps 500;
    }
}
tests {
    test-name test1 {
        interface ge-0/0/0.1;
        test-profile throughput;
        mode initiate-and-terminate;
        family ccc;
        direction nni;
    }
}
"#,
        );
        assert_eq!(initiator.profiles[0].test_duration.as_deref(), Some("20m"));
        assert_eq!(initiator.profiles[0].bandwidth_kbps.as_deref(), Some("500"));
        let test = &initiator.tests[0];
        assert_eq!(test.test_interface.as_deref(), Some("ge-0/0/0.1"));
        assert_eq!(test.family.as_deref(), Some("ccc"));
        assert_eq!(test.direction.as_deref(), Some("nni"));

        let reflector = rfc2544(
            "tests {\n    test-name test1 {\n        interface ge-0/0/4.1;\n        mode reflect;\n        reflector-port 25;\n        family ccc;\n        direction nni;\n    }\n}",
        );
        let test = &reflector.tests[0];
        assert_eq!(test.reflector_port.as_deref(), Some("25"));
        assert_eq!(test.direction.as_deref(), Some("nni"));
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_every_test_statement() {
        let rfc = rfc2544(
            r#"
profiles {
    test-profile latency {
        test-type latency;
        step-percent 10;
    }
}
tests {
    test-name full {
        destination-ipv4-address 10.0.0.2;
        destination-mac-address 00:11:22:33:44:55;
        destination-udp-port 4001;
        direction egress;
        disable-signature-check;
        dscp-code-points af11;
        family bridge;
        forwarding-class expedited-forwarding;
        halt-on-prefix-down;
        in-service;
        ip-swap;
        ivlan-cfi 0;
        ivlan-id 100;
        ivlan-priority 3;
        mode reflect;
        outer-tag-protocol-id 0x8100;
        ovlan-cfi 1;
        ovlan-id 200;
        ovlan-priority 5;
        packet-loss-priority medium-high;
        receive-failure-threshold 10;
        reflect-etype 0x0800;
        reflect-mode mac-swap;
        reflector-port 25;
        service-type elan;
        skip-arp-iteration;
        source-ipv4-address 10.0.0.1;
        source-mac-address 00:aa:bb:cc:dd:ee;
        source-udp-port 4002;
        test-finish-wait-duration 5;
        test-interface ge-0/0/1.0;
        test-iterator-duration 60;
        test-iterator-pass-threshold 2;
        test-profile latency;
        timestamp-format nanoseconds;
        transmit-failure-threshold 20;
        udp-tcp-port-swap;
        vlan-cfi 0;
        vlan-id 300;
        vlan-priority 7;
    }
    test-name bare;
}
"#,
        );
        assert_eq!(rfc.profiles[0].step_percent.as_deref(), Some("10"));
        assert_eq!(rfc.profiles[0].test_duration, None);
        assert_eq!(rfc.tests.len(), 2);
        let t = &rfc.tests[0];
        assert_eq!(t.destination_mac_address.as_deref(), Some("00:11:22:33:44:55"));
        assert_eq!(t.direction.as_deref(), Some("egress"));
        assert_eq!(t.dscp_code_points.as_deref(), Some("af11"));
        assert_eq!(t.family.as_deref(), Some("bridge"));
        assert_eq!(t.forwarding_class.as_deref(), Some("expedited-forwarding"));
        assert_eq!(
            (
                t.ivlan_cfi.as_deref(),
                t.ivlan_id.as_deref(),
                t.ivlan_priority.as_deref()
            ),
            (Some("0"), Some("100"), Some("3"))
        );
        assert_eq!(t.outer_tag_protocol_id.as_deref(), Some("0x8100"));
        assert_eq!(
            (
                t.ovlan_cfi.as_deref(),
                t.ovlan_id.as_deref(),
                t.ovlan_priority.as_deref()
            ),
            (Some("1"), Some("200"), Some("5"))
        );
        assert_eq!(t.packet_loss_priority.as_deref(), Some("medium-high"));
        assert_eq!(t.receive_failure_threshold.as_deref(), Some("10"));
        assert_eq!(t.reflect_etype.as_deref(), Some("0x0800"));
        assert_eq!(t.reflect_mode.as_deref(), Some("mac-swap"));
        assert_eq!(t.service_type.as_deref(), Some("elan"));
        assert_eq!(t.source_mac_address.as_deref(), Some("00:aa:bb:cc:dd:ee"));
        assert_eq!(t.source_udp_port.as_deref(), Some("4002"));
        assert_eq!(t.test_finish_wait_duration.as_deref(), Some("5"));
        assert_eq!(t.test_iterator_duration.as_deref(), Some("60"));
        assert_eq!(t.test_iterator_pass_threshold.as_deref(), Some("2"));
        assert_eq!(t.timestamp_format.as_deref(), Some("nanoseconds"));
        assert_eq!(t.transmit_failure_threshold.as_deref(), Some("20"));
        assert_eq!(
            (t.vlan_cfi.as_deref(), t.vlan_id.as_deref(), t.vlan_priority.as_deref()),
            (Some("0"), Some("300"), Some("7"))
        );
        assert!(t.disable_signature_check && t.halt_on_prefix_down && t.in_service);
        assert!(t.ip_swap && t.skip_arp_iteration && t.udp_tcp_port_swap);
        let bare = &rfc.tests[1];
        assert_eq!(bare.name, "bare");
        assert!(bare.mode.is_none() && !bare.in_service && !bare.ip_swap);
    }
}
