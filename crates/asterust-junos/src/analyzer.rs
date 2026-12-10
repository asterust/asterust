//! `analyzer`
//! `ethernet-switching-options { analyzer <name> { ... } }` and `forwarding-options { analyzer <name> { ... } }`.
//!
//! Port mirroring: the traffic that is mirrored and where the copies go. Switches without the Enhanced Layer 2
//! Software configure it under `ethernet-switching-options`, the others under `forwarding-options`. The nested
//! `routing-instance` statements of the ELS syntax are not extracted so far.
//!
//! # See also
//!
//! - [analyzer](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/analyzer-edit-ethernet-switching-options.html)
//! - [input](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/input-port-mirroring-els.html)
//! - [ingress](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ingress-port-mirroring-els.html)
//! - [egress](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/egress-port-mirroring-els.html)
//! - [output](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/output-port-mirroring-els.html)
//! - [interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-port-mirroring-els.html)
//! - [vlan](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-port-mirroring-els.html)
//! - [bridge-domain](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/bridge-domain-edit-forwarding-options-mx.html)
//! - [next-hop-group](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/next-hop-group-edit-forwarding-options-analyzer.html)
//! - [ip-address](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/ip-address-edit-ethernet-switching-options-analyzer-qfx-series.html)
//! - [maximum-packet-length](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/maximum-packet-length-edit-forwarding-options.html)
//! - [rate](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rate-edit-forwarding-options.html)
//! - [Configuring Port Mirroring and Analyzers](https://networkingdocs.hpe.com/documentation/us/en/software/junos/network-mgmt/topics/topic-map/port-mirroring-and-analyzers-configuring.html), for the examples behind the tests

use crate::{active_children, list_values, split_name};
use asterust::config::ConfigLine;

/// The `ingress` or `egress` traffic of an analyzer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnalyzerTraffic {
    /// Interface names, or `all`.
    pub interfaces: Vec<String>,
    pub vlans: Vec<String>,
    pub bridge_domains: Vec<String>,
}

/// An `analyzer <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Analyzer {
    pub name: String,
    /// `high` for an analyzer whose output is a VLAN (switches without ELS).
    pub loss_priority: Option<String>,
    /// One in every `ratio` packets is mirrored (switches without ELS).
    pub ratio: Option<String>,
    pub ingress: AnalyzerTraffic,
    pub egress: AnalyzerTraffic,
    /// Packets mirrored per second, from `input { rate <n>; }`.
    pub rate: Option<String>,
    /// The length mirrored packets are truncated to, from `input { maximum-packet-length <n>; }`.
    pub maximum_packet_length: Option<String>,
    pub output_interface: Option<String>,
    pub output_vlan: Option<String>,
    pub output_bridge_domain: Option<String>,
    pub output_next_hop_group: Option<String>,
    pub output_ip_address: Option<String>,
}

/// Values of every `<keyword> <value>;`, `<keyword> [ <value> ... ];` and `<keyword> { <value>; ... }` of `parent`.
fn values(parent: Option<&ConfigLine>, keyword: &str) -> Vec<String> {
    let Some(parent) = parent else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for child in active_children(parent) {
        let own = if child.text == keyword {
            Some("")
        } else {
            child.arg(keyword)
        };
        let Some(own) = own else { continue };
        let words: Vec<&str> = std::iter::once(own)
            .chain(active_children(child).map(|grandchild| grandchild.text.as_str()))
            .collect();
        found.extend(list_values(&words.join(" ")));
    }
    found
}

fn value(parent: Option<&ConfigLine>, keyword: &str) -> Option<String> {
    values(parent, keyword).into_iter().next()
}

fn block<'a>(parent: Option<&'a ConfigLine>, name: &str) -> Option<&'a ConfigLine> {
    parent.and_then(|parent| active_children(parent).find(|child| child.text == name))
}

fn traffic(direction: Option<&ConfigLine>) -> AnalyzerTraffic {
    AnalyzerTraffic {
        interfaces: values(direction, "interface"),
        vlans: values(direction, "vlan"),
        bridge_domains: values(direction, "bridge-domain"),
    }
}

fn parse_analyzer(name: &str, analyzer: &ConfigLine) -> Analyzer {
    let input = block(Some(analyzer), "input");
    let output = block(Some(analyzer), "output");
    Analyzer {
        name: name.to_string(),
        loss_priority: value(Some(analyzer), "loss-priority"),
        ratio: value(Some(analyzer), "ratio"),
        ingress: traffic(block(input, "ingress")),
        egress: traffic(block(input, "egress")),
        rate: value(input, "rate"),
        maximum_packet_length: value(input, "maximum-packet-length"),
        output_interface: value(output, "interface"),
        output_vlan: value(output, "vlan"),
        output_bridge_domain: value(output, "bridge-domain"),
        output_next_hop_group: value(output, "next-hop-group"),
        output_ip_address: value(output, "ip-address"),
    }
}

/// The analyzers of `parent`, written `analyzer <name> { ... }` or `analyzer { <name> { ... } }`.
pub(crate) fn parse_analyzers(parent: &ConfigLine) -> Vec<Analyzer> {
    let mut analyzers = Vec::new();
    for child in active_children(parent) {
        if child.text == "analyzer" {
            for named in active_children(child) {
                if let Some(name) = named.text.split_whitespace().next() {
                    analyzers.push(parse_analyzer(name, named));
                }
            }
        } else if let Some(arg) = child.arg("analyzer") {
            analyzers.push(parse_analyzer(split_name(arg).0, child));
        }
    }
    analyzers
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use crate::forwarding_options::forwarding_options;
    use asterust::config::juniper;

    // Adapted from the Network Management and Monitoring Guide, Configuring Port Mirroring and Analyzers: the
    // `ethernet-switching-options` analyzer of the non-ELS verification, and the `forwarding-options` results of the
    // local and remote examples; see the README "Sources".
    #[test]
    fn reads_the_guide_analyzers() {
        let non_els = ethernet_switching_options(&juniper::parse_braces(
            r#"
ethernet-switching-options {
    analyzer employee-monitor {
        loss-priority high;
        input {
            ingress {
                interface ge-0/0/0.0;
                interface ge-0/0/1.0;
            }
        }
        output {
            vlan {
                remote-analyzer;
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .analyzers;
        assert_eq!(non_els.len(), 1);
        assert_eq!(non_els[0].name, "employee-monitor");
        assert_eq!(non_els[0].loss_priority.as_deref(), Some("high"));
        assert_eq!(non_els[0].ingress.interfaces, ["ge-0/0/0.0", "ge-0/0/1.0"]);
        assert_eq!(non_els[0].output_vlan.as_deref(), Some("remote-analyzer"));
        assert!(non_els[0].egress.interfaces.is_empty() && non_els[0].output_interface.is_none());

        let els = forwarding_options(&juniper::parse_braces(
            r#"
forwarding-options {
    analyzer {
        employee-monitor {
            input {
                ingress {
                    interface ge-0/0/0.0;
                    interface ge-0/0/1.0;
                }
            }
            output {
                interface ge-0/0/10.0;
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .analyzers;
        assert_eq!(els[0].name, "employee-monitor");
        assert_eq!(els[0].ingress.interfaces, ["ge-0/0/0.0", "ge-0/0/1.0"]);
        assert_eq!(els[0].output_interface.as_deref(), Some("ge-0/0/10.0"));

        let remote = forwarding_options(&juniper::parse_braces(
            r#"
forwarding-options {
    analyzer employee-monitor {
        input {
            ingress {
                interface ge-0/0/0.0;
                interface ge-0/0/1.0;
            }
            egress {
                interface ge-0/0/0.0;
                interface ge-0/0/1.0;
            }
            maximum-packet-length 128;
            rate 2;
        }
        output {
            vlan {
                remote-analyzer;
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .analyzers;
        assert_eq!(remote[0].egress.interfaces, ["ge-0/0/0.0", "ge-0/0/1.0"]);
        assert_eq!(remote[0].maximum_packet_length.as_deref(), Some("128"));
        assert_eq!(remote[0].rate.as_deref(), Some("2"));
        assert_eq!(remote[0].output_vlan.as_deref(), Some("remote-analyzer"));
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_other_forms() {
        let analyzers = ethernet_switching_options(&juniper::parse_braces(
            r#"
ethernet-switching-options {
    analyzer web {
        ratio 200;
        input {
            ingress {
                interface all;
                vlan [ 100 200 ];
            }
            egress {
                interface {
                    xe-0/0/1.0;
                    xe-0/0/2.0;
                }
                bridge-domain bd1;
            }
        }
        output {
            interface ge-0/0/9.0;
            ip-address 192.0.2.9;
            next-hop-group nhg;
            bridge-domain bd9;
            vlan 999;
        }
    }
    analyzer {
        first {
            output {
                interface ge-0/0/1.0;
            }
        }
        second {
            input {
                ingress {
                    vlan v1;
                }
            }
        }
    }
    inactive: analyzer off {
        ratio 2;
    }
}
"#,
        ))
        .unwrap()
        .analyzers;
        assert_eq!(analyzers.len(), 3);
        let web = &analyzers[0];
        assert_eq!(web.ratio.as_deref(), Some("200"));
        assert_eq!(web.ingress.interfaces, ["all"]);
        assert_eq!(web.ingress.vlans, ["100", "200"]);
        assert_eq!(web.egress.interfaces, ["xe-0/0/1.0", "xe-0/0/2.0"]);
        assert_eq!(web.egress.bridge_domains, ["bd1"]);
        assert_eq!(web.output_interface.as_deref(), Some("ge-0/0/9.0"));
        assert_eq!(web.output_ip_address.as_deref(), Some("192.0.2.9"));
        assert_eq!(web.output_next_hop_group.as_deref(), Some("nhg"));
        assert_eq!(web.output_bridge_domain.as_deref(), Some("bd9"));
        assert_eq!(web.output_vlan.as_deref(), Some("999"));
        assert_eq!(analyzers[1].name, "first");
        assert_eq!(analyzers[2].ingress.vlans, ["v1"]);
    }
}
