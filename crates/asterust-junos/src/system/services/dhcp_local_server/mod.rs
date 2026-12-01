//! `dhcp-local-server`
//! `system { services { dhcp-local-server { ... } } }`.
//!
//! The server, its `dhcpv6` block, each group, each group interface and each dual-stack group take
//! the same statements, read into [`DhcpOptions`].
//!
//! # See also
//!
//! - [dhcp-local-server](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcp-local-server-edit-system-services.html)
//! - [group (System Services DHCP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-edit-group-dhcp-local-server.html)
//! - [interface (System Services DHCP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-edit-interface-dhcp-local-server.html)
//! - [interface-tag (DHCP Local Server)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-services-dhcp-local-server-group-interface-tag.html)
//! - [dual-stack-group (DHCP Local Server)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-services-dhcp-local-server-dual-stack-group.html)
//! - [classification-key (DHCP Local Server)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-services-dhcp-local-server-dual-stack-group-classification-key.html)
//! - [on-demand-address-allocation](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-services-dhcp-local-server-dual-stack-group-on-demand-address-allocation.html)

mod options;
mod overrides;

pub use options::{
    DhcpActiveLeasequery, DhcpActiveLeasequeryLimits, DhcpAuthentication, DhcpBfd, DhcpBulkLeasequery,
    DhcpDynamicProfile, DhcpDynamicServerGroup, DhcpDynamicServerInterface, DhcpFingerprintServer,
    DhcpFingerprintServerGroup, DhcpLeaseTimeValidation, DhcpLivenessDetection, DhcpOptions, DhcpReconfigure,
    DhcpShortCycleProtection, DhcpUsernameInclude,
};
pub use overrides::{DhcpDelay, DhcpMatch, DhcpOverrides};

use crate::{arg_of, args_of, child_block, has_leaf, named_children};
use asterust::config::ConfigLine;
use options::parse_options;

/// An `interface <name>` of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DhcpGroupInterface {
    pub name: String,
    pub exclude: bool,
    pub trace: bool,
    /// The last interface of an `upto` range.
    pub upto: Option<String>,
    pub options: DhcpOptions,
}

/// An `interface-tag <name>` of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DhcpInterfaceTag {
    pub name: String,
    pub access_profile: Option<String>,
    pub options: DhcpOptions,
}

/// A `group <name>` of `dhcp-local-server`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DhcpLocalServerGroup {
    pub name: String,
    /// Each `interface` as written.
    pub interfaces: Vec<String>,
    /// The `interface` entries with their own options.
    pub interface_details: Vec<DhcpGroupInterface>,
    pub interface_tags: Vec<DhcpInterfaceTag>,
    pub options: DhcpOptions,
}

/// A `classification-key` of a dual-stack group.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DhcpClassificationKey {
    pub circuit_id: Option<String>,
    pub mac_address: Option<String>,
    pub remote_id: Option<String>,
}

/// A `dual-stack-group <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DhcpDualStackGroup {
    pub name: String,
    pub access_profile: Option<String>,
    pub classification_key: Option<DhcpClassificationKey>,
    pub dual_stack_interface_client_limit: Option<String>,
    pub on_demand_address_allocation: bool,
    pub protocol_master: Option<String>,
    pub options: DhcpOptions,
}

/// The `system services dhcp-local-server` settings.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DhcpLocalServer {
    pub groups: Vec<DhcpLocalServerGroup>,
    /// Groups under `dhcpv6`.
    pub dhcpv6_groups: Vec<DhcpLocalServerGroup>,
    /// The statements written directly under `dhcp-local-server`.
    pub options: DhcpOptions,
    /// The statements written directly under `dhcpv6`.
    pub dhcpv6_options: Option<DhcpOptions>,
    pub dual_stack_groups: Vec<DhcpDualStackGroup>,
}

fn parse_group(name: &str, group: &ConfigLine) -> DhcpLocalServerGroup {
    DhcpLocalServerGroup {
        name: name.to_string(),
        interfaces: args_of(group, "interface").into_iter().map(str::to_string).collect(),
        interface_details: named_children(group, "interface")
            .map(|(arg, interface)| {
                let mut words = arg.split_whitespace();
                let name = words.next().unwrap_or_default().to_string();
                let rest: Vec<&str> = words.collect();
                DhcpGroupInterface {
                    name,
                    exclude: has_leaf(interface, "exclude") || rest.contains(&"exclude"),
                    trace: has_leaf(interface, "trace") || rest.contains(&"trace"),
                    upto: arg_of(interface, "upto").map(str::to_string).or_else(|| {
                        rest.iter()
                            .position(|w| *w == "upto")
                            .and_then(|i| rest.get(i + 1))
                            .map(|w| w.to_string())
                    }),
                    options: parse_options(interface),
                }
            })
            .collect(),
        interface_tags: named_children(group, "interface-tag")
            .map(|(name, tag)| DhcpInterfaceTag {
                name: name.to_string(),
                access_profile: arg_of(tag, "access-profile").map(str::to_string),
                options: parse_options(tag),
            })
            .collect(),
        options: parse_options(group),
    }
}

fn parse_groups(parent: &ConfigLine) -> Vec<DhcpLocalServerGroup> {
    named_children(parent, "group")
        .map(|(name, group)| parse_group(name, group))
        .collect()
}

pub(super) fn parse_dhcp_local_server(server: &ConfigLine) -> DhcpLocalServer {
    let dhcpv6 = child_block(server, "dhcpv6");
    DhcpLocalServer {
        groups: parse_groups(server),
        dhcpv6_groups: dhcpv6.map(parse_groups).unwrap_or_default(),
        options: parse_options(server),
        dhcpv6_options: dhcpv6.map(parse_options),
        dual_stack_groups: named_children(server, "dual-stack-group")
            .map(|(name, group)| DhcpDualStackGroup {
                name: name.to_string(),
                access_profile: arg_of(group, "access-profile").map(str::to_string),
                classification_key: child_block(group, "classification-key").map(|key| DhcpClassificationKey {
                    circuit_id: arg_of(key, "circuit-id").map(str::to_string),
                    mac_address: arg_of(key, "mac-address").map(str::to_string),
                    remote_id: arg_of(key, "remote-id").map(str::to_string),
                }),
                dual_stack_interface_client_limit: arg_of(group, "dual-stack-interface-client-limit")
                    .map(str::to_string),
                on_demand_address_allocation: has_leaf(group, "on-demand-address-allocation"),
                protocol_master: arg_of(group, "protocol-master").map(str::to_string),
                options: parse_options(group),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::system::system;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    const SERVER: &str = r#"
system {
    services {
        dhcp-local-server {
            authentication {
                password "$9$secret"; ## SECRET-DATA
                username-include {
                    circuit-type;
                    client-id exclude-headers;
                    delimiter ".";
                    domain-name example.net;
                    interface-description logical-interface;
                    option-82 circuit-id;
                    user-prefix lab;
                    vlan-tags;
                }
            }
            active-leasequery {
                peer-address {
                    192.0.2.50;
                }
                timeout 60;
                exclude-interface ge-0/0/9.0;
            }
            allow-active-leasequery {
                idle-timeout 30;
            }
            allow-bulk-leasequery {
                max-connections 4;
                restricted-requestor;
            }
            allow-leasequery {
                restricted-requestor;
            }
            dynamic-profile access {
                aggregate-clients merge;
                use-primary primary-profile;
            }
            duplicate-clients-in-subnet option-82;
            fingerprint-server-group {
                fingerprint-server-group fp1 {
                    address 192.0.2.70 {
                        routing-instance mgmt_junos;
                    }
                }
            }
            forward-snooped-clients all-interfaces;
            interface-traceoptions {
                file dhcp-if.log;
                flag all;
            }
            lease-time-validation {
                lease-time-threshold 600;
                violation-action override-lease;
            }
            liveness-detection {
                failure-action clear-binding;
                method {
                    bfd {
                        version automatic;
                        minimum-interval 500;
                        multiplier 3;
                        no-adaptation;
                        transmit-interval {
                            minimum-interval 300;
                            threshold 800;
                        }
                        detection-time {
                            threshold 1500;
                        }
                        session-mode singlehop;
                        holddown-interval 1000;
                    }
                    layer2-liveness-detection {
                        max-consecutive-retries 5;
                        transmit-interval 20;
                    }
                }
            }
            no-snoop;
            overrides {
                always-process-option-request-option;
                asymmetric-lease-time 3600;
                client-discover-match option60-and-option82;
                delay-offer {
                    based-on option-82 {
                        equals {
                            ascii "circuit-1";
                        }
                        starts-with {
                            hexadecimal 0a0b;
                        }
                    }
                    delay-time 2;
                }
                dual-stack ds1;
                include-option-82 {
                    forcerenew;
                }
                interface-client-limit 100;
                process-inform {
                    pool inform-pool;
                }
            }
            pool-match-order {
                ip-address-first;
                option-82;
            }
            reauthenticate lease-renewal remote-id-mismatch;
            reconfigure {
                attempts 5;
                clear-on-abort;
                strict;
                timeout 3;
                token reconf-token;
                trigger {
                    radius-disconnect;
                }
            }
            remote-id-mismatch disconnect;
            requested-ip-network-match 255.255.255.0;
            route-suppression access;
            service-profile svc-default;
            short-cycle-protection lockout-min-time 5 lockout-max-time 60;
        }
    }
}
"#;

    #[test]
    fn extracts_the_server_level_statements() {
        let server = system(&juniper::parse_braces(SERVER))
            .unwrap()
            .services
            .unwrap()
            .dhcp_local_server
            .unwrap();
        let o = &server.options;

        let auth = o.authentication.as_ref().unwrap();
        assert_eq!(
            auth.password.as_ref().map(crate::Secret::expose),
            crate::secret::expected("$9$secret")
        );
        let username = auth.username_include.as_ref().unwrap();
        assert!(username.circuit_type);
        assert!(username.client_id);
        assert!(username.client_id_exclude_headers);
        assert!(!username.client_id_use_automatic_ascii_hex_encoding);
        assert_eq!(username.delimiter.as_deref(), Some("."));
        assert_eq!(username.domain_name.as_deref(), Some("example.net"));
        assert_eq!(username.interface_description.as_deref(), Some("logical-interface"));
        assert!(username.option_82);
        assert!(username.option_82_circuit_id);
        assert!(!username.option_82_remote_id);
        assert_eq!(username.user_prefix.as_deref(), Some("lab"));
        assert!(username.vlan_tags);
        assert!(!username.mac_address);

        let active = o.active_leasequery.as_ref().unwrap();
        assert_eq!(active.peer_addresses, ["192.0.2.50"]);
        assert_eq!(active.timeout.as_deref(), Some("60"));
        assert_eq!(active.exclude_interfaces, ["ge-0/0/9.0"]);
        assert_eq!(
            o.allow_active_leasequery.as_ref().unwrap().idle_timeout.as_deref(),
            Some("30")
        );
        let bulk = o.allow_bulk_leasequery.as_ref().unwrap();
        assert_eq!(bulk.max_connections.as_deref(), Some("4"));
        assert!(bulk.restricted_requestor);
        assert!(o.allow_leasequery);
        assert!(o.allow_leasequery_restricted_requestor);

        assert_eq!(o.dynamic_profiles[0].name, "access");
        assert_eq!(o.dynamic_profiles[0].aggregate_clients.as_deref(), Some("merge"));
        assert_eq!(o.dynamic_profiles[0].use_primary.as_deref(), Some("primary-profile"));
        assert_eq!(o.duplicate_clients_in_subnet.as_deref(), Some("option-82"));
        assert_eq!(o.fingerprint_server_groups[0].name, "fp1");
        assert_eq!(o.fingerprint_server_groups[0].servers[0].address, "192.0.2.70");
        assert_eq!(
            o.fingerprint_server_groups[0].servers[0].routing_instance.as_deref(),
            Some("mgmt_junos")
        );
        assert_eq!(o.forward_snooped_clients.as_deref(), Some("all-interfaces"));
        assert_eq!(
            o.interface_traceoptions.as_ref().unwrap().file.as_deref(),
            Some("dhcp-if.log")
        );
        let validation = o.lease_time_validation.as_ref().unwrap();
        assert_eq!(validation.lease_time_threshold.as_deref(), Some("600"));
        assert_eq!(validation.violation_action.as_deref(), Some("override-lease"));
        assert!(o.no_snoop);
        assert_eq!(o.pool_match_order, ["ip-address-first", "option-82"]);
        assert_eq!(o.reauthenticate, ["lease-renewal", "remote-id-mismatch"]);
        assert!(o.remote_id_mismatch_disconnect);
        assert_eq!(o.requested_ip_network_match.as_deref(), Some("255.255.255.0"));
        assert_eq!(o.route_suppression.as_deref(), Some("access"));
        assert_eq!(o.service_profile.as_deref(), Some("svc-default"));
        let cycle = o.short_cycle_protection.as_ref().unwrap();
        assert_eq!(cycle.lockout_min_time.as_deref(), Some("5"));
        assert_eq!(cycle.lockout_max_time.as_deref(), Some("60"));
        assert!(server.dhcpv6_options.is_none());
    }

    #[test]
    fn extracts_liveness_detection_and_reconfigure() {
        let server = system(&juniper::parse_braces(SERVER))
            .unwrap()
            .services
            .unwrap()
            .dhcp_local_server
            .unwrap();
        let liveness = server.options.liveness_detection.as_ref().unwrap();
        assert_eq!(liveness.failure_action.as_deref(), Some("clear-binding"));
        let bfd = liveness.bfd.as_ref().unwrap();
        assert_eq!(bfd.version.as_deref(), Some("automatic"));
        assert_eq!(bfd.minimum_interval.as_deref(), Some("500"));
        assert_eq!(bfd.multiplier.as_deref(), Some("3"));
        assert!(bfd.no_adaptation);
        assert_eq!(bfd.transmit_interval_minimum_interval.as_deref(), Some("300"));
        assert_eq!(bfd.transmit_interval_threshold.as_deref(), Some("800"));
        assert_eq!(bfd.detection_time_threshold.as_deref(), Some("1500"));
        assert_eq!(bfd.session_mode.as_deref(), Some("singlehop"));
        assert_eq!(bfd.holddown_interval.as_deref(), Some("1000"));
        assert!(liveness.layer2);
        assert_eq!(liveness.layer2_max_consecutive_retries.as_deref(), Some("5"));
        assert_eq!(liveness.layer2_transmit_interval.as_deref(), Some("20"));

        let reconfigure = server.options.reconfigure.as_ref().unwrap();
        assert_eq!(reconfigure.attempts.as_deref(), Some("5"));
        assert!(reconfigure.clear_on_abort);
        assert!(!reconfigure.clear_on_terminate);
        assert!(reconfigure.strict);
        assert_eq!(reconfigure.timeout.as_deref(), Some("3"));
        assert_eq!(reconfigure.token.as_deref(), Some("reconf-token"));
        assert!(reconfigure.trigger_radius_disconnect);
    }

    #[test]
    fn extracts_the_overrides() {
        let server = system(&juniper::parse_braces(SERVER))
            .unwrap()
            .services
            .unwrap()
            .dhcp_local_server
            .unwrap();
        let overrides = server.options.overrides.as_ref().unwrap();
        assert!(overrides.always_process_option_request_option);
        assert_eq!(overrides.asymmetric_lease_time.as_deref(), Some("3600"));
        assert_eq!(
            overrides.client_discover_match.as_deref(),
            Some("option60-and-option82")
        );
        let delay = overrides.delay_offer.as_ref().unwrap();
        assert_eq!(delay.based_on.as_deref(), Some("option-82"));
        assert_eq!(delay.delay_time.as_deref(), Some("2"));
        assert_eq!(delay.matches.len(), 2);
        assert_eq!(delay.matches[0].condition, "equals");
        assert_eq!(delay.matches[0].encoding, "ascii");
        assert_eq!(delay.matches[0].value, "circuit-1");
        assert_eq!(delay.matches[1].condition, "starts-with");
        assert_eq!(delay.matches[1].encoding, "hexadecimal");
        assert_eq!(overrides.dual_stack.as_deref(), Some("ds1"));
        assert!(overrides.include_option_82);
        assert!(overrides.include_option_82_forcerenew);
        assert!(!overrides.include_option_82_nak);
        assert_eq!(overrides.interface_client_limit.as_deref(), Some("100"));
        assert_eq!(overrides.process_inform_pool.as_deref(), Some("inform-pool"));
        assert!(!overrides.rapid_commit);
        assert!(overrides.delay_advertise.is_none());
    }

    #[test]
    fn extracts_groups_interfaces_and_tags() {
        let server = system(&juniper::parse_braces(
            r#"
system {
    services {
        dhcp-local-server {
            group lab {
                authentication {
                    username-include {
                        mac-address;
                    }
                }
                interface ge-1/0/0.100 upto ge-1/0/0.200;
                interface ge-1/0/0.5 {
                    exclude;
                }
                interface ge-1/0/1.0 {
                    trace;
                    overrides {
                        interface-client-limit 5;
                    }
                    service-profile edge;
                }
                interface-tag red {
                    access-profile ap1;
                    short-cycle-protection;
                }
                liveness-detection {
                    failure-action log-only;
                }
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .services
        .unwrap()
        .dhcp_local_server
        .unwrap();
        let group = &server.groups[0];
        assert_eq!(group.name, "lab");
        assert_eq!(group.interfaces.len(), 3);
        assert!(
            group
                .options
                .authentication
                .as_ref()
                .unwrap()
                .username_include
                .as_ref()
                .unwrap()
                .mac_address
        );
        assert_eq!(
            group
                .options
                .liveness_detection
                .as_ref()
                .unwrap()
                .failure_action
                .as_deref(),
            Some("log-only")
        );
        assert_eq!(group.interface_details.len(), 3);
        assert_eq!(group.interface_details[0].name, "ge-1/0/0.100");
        assert_eq!(group.interface_details[0].upto.as_deref(), Some("ge-1/0/0.200"));
        assert!(group.interface_details[1].exclude);
        let tracing = &group.interface_details[2];
        assert!(tracing.trace);
        assert_eq!(tracing.options.service_profile.as_deref(), Some("edge"));
        assert_eq!(
            tracing
                .options
                .overrides
                .as_ref()
                .unwrap()
                .interface_client_limit
                .as_deref(),
            Some("5")
        );
        assert_eq!(group.interface_tags[0].name, "red");
        assert_eq!(group.interface_tags[0].access_profile.as_deref(), Some("ap1"));
        assert!(group.interface_tags[0].options.short_cycle_protection.is_some());
    }

    #[test]
    fn extracts_dhcpv6_and_dual_stack_groups() {
        let server = system(&juniper::parse_braces(
            r#"
system {
    services {
        dhcp-local-server {
            dhcpv6 {
                server-duid-type duid-ll;
                duplicate-clients incoming-interface;
                overrides {
                    delay-advertise {
                        based-on option-37 {
                            not-equals {
                                ascii "ra-1";
                            }
                        }
                        delay-time 4;
                    }
                    delegated-pool pd-pool;
                    rapid-commit;
                }
                dynamic-server {
                    group dyn1 {
                        neighbor-discovery-router-advertisement ndra-pool;
                        interface ge-0/0/3.0 {
                            overrides {
                                ia-na-pool na-pool;
                                interface-client-limit 7;
                            }
                        }
                    }
                }
                group v6 {
                    interface ge-0/0/4.0;
                }
            }
            dual-stack-group ds1 {
                access-profile ap2;
                classification-key {
                    mac-address mac1;
                    circuit-id circuit1;
                }
                dual-stack-interface-client-limit 2;
                on-demand-address-allocation;
                protocol-master dhcpv6;
                reauthenticate lease-renewal;
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .services
        .unwrap()
        .dhcp_local_server
        .unwrap();
        let v6 = server.dhcpv6_options.as_ref().unwrap();
        assert_eq!(v6.server_duid_type.as_deref(), Some("duid-ll"));
        assert_eq!(v6.duplicate_clients.as_deref(), Some("incoming-interface"));
        let overrides = v6.overrides.as_ref().unwrap();
        assert_eq!(overrides.delegated_pool.as_deref(), Some("pd-pool"));
        assert!(overrides.rapid_commit);
        let delay = overrides.delay_advertise.as_ref().unwrap();
        assert_eq!(delay.based_on.as_deref(), Some("option-37"));
        assert_eq!(delay.matches[0].condition, "not-equals");
        assert_eq!(delay.delay_time.as_deref(), Some("4"));
        assert_eq!(v6.dynamic_server[0].name, "dyn1");
        assert_eq!(v6.dynamic_server[0].ndra_pool.as_deref(), Some("ndra-pool"));
        assert_eq!(v6.dynamic_server[0].interfaces[0].name, "ge-0/0/3.0");
        assert_eq!(
            v6.dynamic_server[0].interfaces[0]
                .overrides
                .as_ref()
                .unwrap()
                .ia_na_pool
                .as_deref(),
            Some("na-pool")
        );
        assert_eq!(server.dhcpv6_groups[0].name, "v6");
        assert_eq!(server.dhcpv6_groups[0].interfaces, ["ge-0/0/4.0"]);

        let dual = &server.dual_stack_groups[0];
        assert_eq!(dual.name, "ds1");
        assert_eq!(dual.access_profile.as_deref(), Some("ap2"));
        let key = dual.classification_key.as_ref().unwrap();
        assert_eq!(key.mac_address.as_deref(), Some("mac1"));
        assert_eq!(key.circuit_id.as_deref(), Some("circuit1"));
        assert_eq!(key.remote_id, None);
        assert_eq!(dual.dual_stack_interface_client_limit.as_deref(), Some("2"));
        assert!(dual.on_demand_address_allocation);
        assert_eq!(dual.protocol_master.as_deref(), Some("dhcpv6"));
        assert_eq!(dual.options.reauthenticate, ["lease-renewal"]);
    }

    #[test]
    fn bare_dhcp_local_server_has_no_options() {
        let server = system(&juniper::parse_braces(
            "system {\n    services {\n        dhcp-local-server {\n            group g {\n                interface ge-0/0/0.0;\n            }\n        }\n    }\n}\n",
        ))
        .unwrap()
        .services
        .unwrap()
        .dhcp_local_server
        .unwrap();
        assert_eq!(server.options, Default::default());
        assert!(server.dual_stack_groups.is_empty());
        assert_eq!(server.groups[0].options, Default::default());
    }
}
