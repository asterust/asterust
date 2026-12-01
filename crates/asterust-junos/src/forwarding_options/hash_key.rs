//! `hash-key`
//! `forwarding-options { hash-key { family inet | inet6 | mpls | multiservice { ... } } }`.
//!
//! The packet fields that load balancing hashes on.
//!
//! # See also
//!
//! - [hash-key (Forwarding Options)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/hash-key-edit-forwarding-options.html)
//! - [family inet](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/family-edit-forwarding-options-hash-key-inet.html)
//! - [family mpls](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/family-edit-forwarding-options-hash-key-mpls.html)
//! - [family multiservice](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/family-edit-forwarding-options-hash-key-multiservice.html)
//! - [Load Balancing MPLS Traffic](https://networkingdocs.hpe.com/documentation/us/en/software/junos/mpls/topics/topic-map/load-balancing-mpls-traffic.html), for the examples behind the tests

use crate::{active_children, child_block, has_leaf, named_children};
use asterust::config::ConfigLine;

/// The `family inet` hash key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct HashKeyInet {
    pub layer_3: bool,
    pub layer_4: bool,
    pub inner_vlan_id: bool,
    pub outer_vlan_id: bool,
    pub session_id: bool,
    pub symmetric_hash: bool,
    pub symmetric_hash_complement: bool,
}

/// The `family inet6` hash key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct HashKeyInet6 {
    pub layer_3: bool,
    /// The fields of `layer-3 { ... }`, e.g. `source-address`.
    pub layer_3_fields: Vec<String>,
    pub layer_4: bool,
    /// The fields of `layer-4 { ... }`, e.g. `destination-port`.
    pub layer_4_fields: Vec<String>,
    pub no_incoming_port: bool,
    pub session_id: bool,
}

/// The `family mpls` hash key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct HashKeyMpls {
    pub all_labels: bool,
    pub bottom_label_1: bool,
    pub bottom_label_2: bool,
    pub bottom_label_3: bool,
    pub label_1: bool,
    pub label_2: bool,
    pub label_3: bool,
    pub no_labels: bool,
    pub no_label_1_exp: bool,
    /// `ether-pseudowire`, under `payload` or directly under the family.
    pub ether_pseudowire: bool,
    pub zero_control_word: bool,
    /// `payload { ip }`.
    pub payload_ip: bool,
    pub payload_ip_disable: bool,
    pub payload_ip_layer_3_only: bool,
    /// `port-data` is configured.
    pub port_data: bool,
    /// The bytes of `port-data { ... }`, e.g. `source-msb`.
    pub port_data_fields: Vec<String>,
}

/// The `family multiservice` hash key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct HashKeyMultiservice {
    pub destination_mac: bool,
    pub source_mac: bool,
    pub label_1: bool,
    pub label_2: bool,
    pub payload_ip: bool,
    /// `source-ip-only` or `destination-ip-only`, from `payload { ip { layer-3 } }`.
    pub payload_ip_layer_3: Option<String>,
    pub payload_ip_layer_3_only: bool,
    pub payload_ip_layer_4: bool,
    pub payload_ip_inner_vlan_id: bool,
    pub payload_ip_outer_vlan_id: bool,
    pub symmetric_hash: bool,
    pub symmetric_hash_complement: bool,
}

/// The `hash-key` of `forwarding-options`; each family is `None` unless it is configured.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct HashKey {
    pub inet: Option<HashKeyInet>,
    pub inet6: Option<HashKeyInet6>,
    pub mpls: Option<HashKeyMpls>,
    pub multiservice: Option<HashKeyMultiservice>,
}

fn complement(family: &ConfigLine) -> bool {
    child_block(family, "symmetric-hash").is_some_and(|block| has_leaf(block, "complement"))
}

fn children(block: Option<&ConfigLine>) -> Vec<String> {
    block.map_or_else(Vec::new, |b| active_children(b).map(|c| c.text.clone()).collect())
}

fn parse_inet(family: &ConfigLine) -> HashKeyInet {
    HashKeyInet {
        layer_3: has_leaf(family, "layer-3"),
        layer_4: has_leaf(family, "layer-4"),
        inner_vlan_id: has_leaf(family, "inner-vlan-id"),
        outer_vlan_id: has_leaf(family, "outer-vlan-id"),
        session_id: has_leaf(family, "session-id"),
        symmetric_hash: has_leaf(family, "symmetric-hash"),
        symmetric_hash_complement: complement(family),
    }
}

fn parse_inet6(family: &ConfigLine) -> HashKeyInet6 {
    HashKeyInet6 {
        layer_3: has_leaf(family, "layer-3"),
        layer_3_fields: children(child_block(family, "layer-3")),
        layer_4: has_leaf(family, "layer-4"),
        layer_4_fields: children(child_block(family, "layer-4")),
        no_incoming_port: has_leaf(family, "no-incoming-port"),
        session_id: has_leaf(family, "session-id"),
    }
}

fn parse_mpls(family: &ConfigLine) -> HashKeyMpls {
    let payload = child_block(family, "payload");
    let ip = payload.and_then(|p| child_block(p, "ip"));
    let pseudowire = payload
        .and_then(|p| child_block(p, "ether-pseudowire"))
        .or_else(|| child_block(family, "ether-pseudowire"));
    let port_data = ip.and_then(|i| child_block(i, "port-data"));
    HashKeyMpls {
        all_labels: has_leaf(family, "all-labels"),
        bottom_label_1: has_leaf(family, "bottom-label-1"),
        bottom_label_2: has_leaf(family, "bottom-label-2"),
        bottom_label_3: has_leaf(family, "bottom-label-3"),
        label_1: has_leaf(family, "label-1"),
        label_2: has_leaf(family, "label-2"),
        label_3: has_leaf(family, "label-3"),
        no_labels: has_leaf(family, "no-labels"),
        no_label_1_exp: has_leaf(family, "no-label-1-exp"),
        ether_pseudowire: pseudowire.is_some(),
        zero_control_word: pseudowire.is_some_and(|p| has_leaf(p, "zero-control-word")),
        payload_ip: ip.is_some(),
        payload_ip_disable: ip.is_some_and(|i| has_leaf(i, "disable")),
        payload_ip_layer_3_only: ip.is_some_and(|i| has_leaf(i, "layer-3-only")),
        port_data: port_data.is_some(),
        port_data_fields: children(port_data),
    }
}

fn parse_multiservice(family: &ConfigLine) -> HashKeyMultiservice {
    let ip = child_block(family, "payload").and_then(|p| child_block(p, "ip"));
    let ip_flag = |name: &str| ip.is_some_and(|i| has_leaf(i, name));
    HashKeyMultiservice {
        destination_mac: has_leaf(family, "destination-mac"),
        source_mac: has_leaf(family, "source-mac"),
        label_1: has_leaf(family, "label-1"),
        label_2: has_leaf(family, "label-2"),
        payload_ip: ip.is_some(),
        payload_ip_layer_3: ip
            .and_then(|i| child_block(i, "layer-3"))
            .and_then(|block| active_children(block).next())
            .map(|mode| mode.text.clone()),
        payload_ip_layer_3_only: ip_flag("layer-3-only"),
        payload_ip_layer_4: ip_flag("layer-4"),
        payload_ip_inner_vlan_id: ip_flag("inner-vlan-id"),
        payload_ip_outer_vlan_id: ip_flag("outer-vlan-id"),
        symmetric_hash: has_leaf(family, "symmetric-hash"),
        symmetric_hash_complement: complement(family),
    }
}

pub(super) fn parse_hash_key(hash_key: &ConfigLine) -> HashKey {
    let family = |name: &str| {
        named_children(hash_key, "family")
            .find(|(n, _)| *n == name)
            .map(|(_, line)| line)
    };
    HashKey {
        inet: family("inet").map(parse_inet),
        inet6: family("inet6").map(parse_inet6),
        mpls: family("mpls").map(parse_mpls),
        multiservice: family("multiservice").map(parse_multiservice),
    }
}

#[cfg(test)]
mod tests {
    use crate::forwarding_options::forwarding_options;
    use asterust::config::juniper;

    // Adapted from the MPLS Applications User Guide, Load Balancing MPLS Traffic, Configuring Load Balancing Based on
    // MPLS Labels: the examples for the first label with the IP payload and for excluding the EXP bit, and the options
    // list of the `family mpls` statement; see the README "Sources".
    #[test]
    fn reads_the_guide_mpls_hash_keys() {
        let options = forwarding_options(&juniper::parse_braces(
            r#"
forwarding-options {
    hash-key {
        family mpls {
            label-1;
            label-2;
            label-3;
            no-label-1-exp;
            payload {
                ip;
            }
        }
    }
}
"#,
        ))
        .unwrap();
        let mpls = options.hash_key.unwrap().mpls.unwrap();
        assert!(mpls.label_1 && mpls.label_2 && mpls.label_3 && mpls.no_label_1_exp);
        assert!(mpls.payload_ip && !mpls.payload_ip_layer_3_only && !mpls.port_data);
        assert!(!mpls.all_labels && !mpls.no_labels && !mpls.ether_pseudowire);

        let acx = forwarding_options(&juniper::parse_braces(
            r#"
forwarding-options {
    hash-key {
        family mpls {
            all-labels;
            no-labels;
            payload {
                ether-pseudowire;
                ip {
                    layer-3-only;
                    port-data {
                        destination-lsb;
                        destination-msb;
                        source-lsb;
                        source-msb;
                    }
                }
            }
        }
    }
}
"#,
        ))
        .unwrap();
        let mpls = acx.hash_key.unwrap().mpls.unwrap();
        assert!(mpls.all_labels && mpls.no_labels && mpls.ether_pseudowire && !mpls.zero_control_word);
        assert!(mpls.payload_ip && mpls.payload_ip_layer_3_only && !mpls.payload_ip_disable);
        assert!(mpls.port_data);
        assert_eq!(
            mpls.port_data_fields,
            ["destination-lsb", "destination-msb", "source-lsb", "source-msb"]
        );
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_other_families() {
        let hash_key = forwarding_options(&juniper::parse_braces(
            r#"
forwarding-options {
    hash-key {
        family inet {
            layer-3;
            layer-4;
            inner-vlan-id;
            session-id;
            symmetric-hash {
                complement;
            }
        }
        family inet6 {
            layer-3 {
                source-address;
                traffic-class;
            }
            layer-4 {
                destination-port;
            }
            no-incoming-port;
        }
        family mpls {
            bottom-label-1;
            ether-pseudowire {
                zero-control-word;
            }
            payload {
                ip {
                    disable;
                }
            }
        }
        family multiservice {
            source-mac;
            destination-mac;
            label-1;
            payload {
                ip {
                    layer-3 {
                        source-ip-only;
                    }
                    layer-4;
                    outer-vlan-id;
                }
            }
            symmetric-hash;
        }
    }
}
"#,
        ))
        .unwrap()
        .hash_key
        .unwrap();
        let inet = hash_key.inet.unwrap();
        assert!(inet.layer_3 && inet.layer_4 && inet.inner_vlan_id && inet.session_id);
        assert!(inet.symmetric_hash && inet.symmetric_hash_complement && !inet.outer_vlan_id);
        let inet6 = hash_key.inet6.unwrap();
        assert!(inet6.layer_3 && inet6.layer_4 && inet6.no_incoming_port && !inet6.session_id);
        assert_eq!(inet6.layer_3_fields, ["source-address", "traffic-class"]);
        assert_eq!(inet6.layer_4_fields, ["destination-port"]);
        let mpls = hash_key.mpls.unwrap();
        assert!(mpls.bottom_label_1 && mpls.ether_pseudowire && mpls.zero_control_word && mpls.payload_ip_disable);
        let multiservice = hash_key.multiservice.unwrap();
        assert!(multiservice.source_mac && multiservice.destination_mac && multiservice.label_1);
        assert!(multiservice.payload_ip && multiservice.payload_ip_layer_4 && multiservice.payload_ip_outer_vlan_id);
        assert_eq!(multiservice.payload_ip_layer_3.as_deref(), Some("source-ip-only"));
        assert!(multiservice.symmetric_hash && !multiservice.symmetric_hash_complement && !multiservice.label_2);
    }

    #[test]
    fn missing_families_are_none() {
        let options = forwarding_options(&juniper::parse_braces(
            "forwarding-options {\n    hash-key {\n        family inet {\n            layer-3;\n        }\n    }\n}\n",
        ))
        .unwrap();
        let hash_key = options.hash_key.unwrap();
        assert!(hash_key.inet.is_some());
        assert!(hash_key.inet6.is_none() && hash_key.mpls.is_none() && hash_key.multiservice.is_none());
        assert!(forwarding_options(&juniper::parse_braces("system {\n    host-name r1;\n}\n")).is_none());
    }
}
