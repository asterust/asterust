//! `dhcp`, `dhcp-client` and `dhcpv6-client`
//! `interfaces { <name> { unit <n> { family inet | inet6 { dhcp | dhcp-client | dhcpv6-client { ... } } } } }`.
//!
//! # See also
//!
//! - [dhcp-client](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcp-client-edit-interfaces-srx.html)
//! - [dhcpv6-client](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcpv6-client-edit-interfaces.html)
//! - [client-identifier (Interfaces)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interfaces-edit-client-identifier.html)
//! - [client-identifier (DHCP Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/client-identifier-edit-interfaces-dhcp-client.html)
//! - [client-identifier (DHCPv6 Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/client-identifier-edit-interfaces-dhcpv6-client.html)
//! - [user-id](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/user-id-edit-interfaces-client-identifer.html)
//! - [prefix (DHCP Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/prefix-edit-interfaces-client-identifier.html)
//! - [no-dns-propagation](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interfaces-edit-no-dns-propagate.html)
//! - [force-discover (DHCP Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcp-client-force-discover.html)
//! - [lease-time](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/lease-time-edit-interfaces.html)
//! - [lease-time (dhcp-client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/lease-time-edit-interfaces-dhcp-client.html)
//! - [retransmission-attempt (DHCP Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/retransmission-attempt-edit-interfaces-dhcp-client.html)
//! - [retransmission-attempt (DHCPv6 Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/retransmission-attempt-edit-interfaces-dhcpv6-client.html)
//! - [retransmission-interval (DHCP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/retransmission-interval-edit-interfaces.html)
//! - [retransmission-interval (DHCP Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/retransmission-interval-edit-interfaces-dhcp-client.html)
//! - [server-address](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/server-address-edit-interfaces.html)
//! - [server-address (dhcp-client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/server-address-edit-interfaces-srx.html)
//! - [update-server](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/update-server-edit-interfaces.html)
//! - [update-server (dhcp-client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/update-server-edit-interfaces-dhcp-client.html)
//! - [update-server (dhcpv6-client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/update-server-edit-interfaces-dhcpv6-client.html)
//! - [vendor-id (Interfaces)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interfaces-edit-vendor-id.html)
//! - [vendor-id (DHCP Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vendor-id-edit-interfaces-srx.html)
//! - [client-ia-type](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/client-ia-type-edit-interfaces.html)
//! - [client-type](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/client-type-edit-interfaces.html)
//! - [req-option](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/req-option-edit-interfaces.html)
//! - [rapid-commit (DHCPv6 Client)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rapid-commit-edit-interfaces.html)
//! - [update-router-advertisement](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/update-router-advertisement-edit-interfaces-dhcpv6-client.html)
//! - [preferred-prefix-length](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcpv6-preferred-prefix-length.html)
//! - [sub-prefix-length](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcpv6-sub-prefix-length.html)

use crate::{
    active_children, arg_of, args_of, child_block, has_leaf, list_values, named_children, statement_words, value_after,
};
use asterust::config::ConfigLine;

/// The `client-identifier` of a DHCP client.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DhcpClientIdentifier {
    /// The `ascii` value written directly under `client-identifier`.
    pub ascii: Option<String>,
    /// The `hexadecimal` value written directly under `client-identifier`.
    pub hexadecimal: Option<String>,
    pub hardware_type: Option<String>,
    /// The `ascii` value of `user-id`.
    pub user_id_ascii: Option<String>,
    /// The `hexadecimal` value of `user-id`.
    pub user_id_hexadecimal: Option<String>,
    /// `logical` or `device`.
    pub use_interface_description: Option<String>,
    /// The names of `prefix`, e.g. `host-name` and `routing-instance-name`.
    pub prefix: Vec<String>,
}

/// A `dhcp` or `dhcp-client` block of an IPv4 family.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DhcpClient {
    pub client_identifier: Option<DhcpClientIdentifier>,
    pub force_discover: bool,
    /// Seconds or `infinite`.
    pub lease_time: Option<String>,
    pub no_dns_install: bool,
    pub no_dns_propagation: bool,
    /// `options no-hostname`.
    pub options_no_hostname: bool,
    pub retransmission_attempt: Option<String>,
    /// Seconds.
    pub retransmission_interval: Option<String>,
    pub server_address: Option<String>,
    pub update_server: bool,
    pub vendor_id: Option<String>,
}

/// An `interface` of `update-router-advertisement`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RouterAdvertisementInterface {
    pub name: String,
    pub prefix_identifier: Option<String>,
    pub interface_identifier: Option<String>,
}

/// The `prefix-delegating` block of a DHCPv6 client.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PrefixDelegating {
    pub preferred_prefix_length: Option<String>,
    pub sub_prefix_length: Option<String>,
}

/// The `dhcpv6-client` block of `family inet6`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Dhcpv6Client {
    /// `ia-na` and `ia-pd`, from `client-ia-type`.
    pub client_ia_type: Vec<String>,
    /// `duid-ll`, `duid-llt` or `vendor`, from `client-identifier duid-type`.
    pub client_identifier_duid_type: Option<String>,
    /// `autoconfig` or `stateful`.
    pub client_type: Option<String>,
    pub interface_identifier: Option<String>,
    pub rapid_commit: bool,
    /// Each `req-option`, e.g. `dns-server`.
    pub req_options: Vec<String>,
    pub retransmission_attempt: Option<String>,
    pub update_router_advertisement: Vec<RouterAdvertisementInterface>,
    pub update_server: bool,
    pub use_ra_prefix: bool,
    pub vendor_id: Option<String>,
    pub prefix_delegating: Option<PrefixDelegating>,
}

fn user_id_value(user_id: &ConfigLine, keyword: &str) -> Option<String> {
    // Written `user-id ascii <s>;` or `user-id { ascii <s>; }`.
    let own: Vec<&str> = user_id.text.split_whitespace().skip(1).collect();
    value_after(&own, keyword).or_else(|| arg_of(user_id, keyword).map(str::to_string))
}

fn parse_client_identifier(identifier: &ConfigLine) -> DhcpClientIdentifier {
    let own: Vec<&str> = identifier.text.split_whitespace().skip(1).collect();
    let user_id = active_children(identifier).find(|c| c.text == "user-id" || c.arg("user-id").is_some());
    let prefix = active_children(identifier).find(|c| c.text == "prefix" || c.arg("prefix").is_some());
    let direct = |keyword: &str| value_after(&own, keyword).or_else(|| arg_of(identifier, keyword).map(str::to_string));
    DhcpClientIdentifier {
        ascii: direct("ascii"),
        hexadecimal: direct("hexadecimal"),
        hardware_type: direct("hardware-type"),
        user_id_ascii: user_id.and_then(|u| user_id_value(u, "ascii")),
        user_id_hexadecimal: user_id.and_then(|u| user_id_value(u, "hexadecimal")),
        use_interface_description: arg_of(identifier, "use-interface-description").map(str::to_string),
        prefix: prefix.map_or_else(Vec::new, |p| match p.arg("prefix") {
            Some(list) => list_values(list),
            None => active_children(p).map(|name| name.text.clone()).collect(),
        }),
    }
}

pub(super) fn parse_dhcp_client(client: &ConfigLine) -> DhcpClient {
    let value = |keyword| arg_of(client, keyword).map(str::to_string);
    DhcpClient {
        client_identifier: active_children(client)
            .find(|c| c.text == "client-identifier" || c.arg("client-identifier").is_some())
            .map(parse_client_identifier),
        force_discover: has_leaf(client, "force-discover"),
        lease_time: value("lease-time"),
        no_dns_install: has_leaf(client, "no-dns-install"),
        no_dns_propagation: has_leaf(client, "no-dns-propagation"),
        options_no_hostname: statement_words(client, "options").is_some_and(|words| words.contains(&"no-hostname")),
        retransmission_attempt: value("retransmission-attempt").or_else(|| value("retransmission-attempts")),
        retransmission_interval: value("retransmission-interval"),
        server_address: value("server-address"),
        update_server: has_leaf(client, "update-server"),
        vendor_id: value("vendor-id"),
    }
}

fn parse_router_advertisement(client: &ConfigLine) -> Vec<RouterAdvertisementInterface> {
    let Some(line) = active_children(client)
        .find(|c| c.text == "update-router-advertisement" || c.arg("update-router-advertisement").is_some())
    else {
        return Vec::new();
    };
    // Written `update-router-advertisement interface <name>;` or with `interface <name> { ... }` blocks.
    let inline = line.text.split_whitespace().skip(1).collect::<Vec<_>>();
    let mut found: Vec<_> = value_after(&inline, "interface")
        .map(|name| RouterAdvertisementInterface {
            name,
            prefix_identifier: None,
            interface_identifier: None,
        })
        .into_iter()
        .collect();
    found.extend(
        named_children(line, "interface").map(|(name, block)| RouterAdvertisementInterface {
            name: name.to_string(),
            prefix_identifier: arg_of(block, "prefix-identifier").map(str::to_string),
            interface_identifier: arg_of(block, "interface-identifier").map(str::to_string),
        }),
    );
    found
}

pub(super) fn parse_dhcpv6_client(client: &ConfigLine) -> Dhcpv6Client {
    let value = |keyword| arg_of(client, keyword).map(str::to_string);
    let ia_type = statement_words(client, "client-ia-type").unwrap_or_default();
    let identifier = statement_words(client, "client-identifier");
    Dhcpv6Client {
        client_ia_type: ia_type.into_iter().flat_map(list_values).collect(),
        client_identifier_duid_type: identifier.and_then(|words| value_after(&words, "duid-type")),
        client_type: value("client-type"),
        interface_identifier: value("interface-identifier"),
        rapid_commit: has_leaf(client, "rapid-commit"),
        req_options: args_of(client, "req-option")
            .into_iter()
            .flat_map(list_values)
            .collect(),
        retransmission_attempt: value("retransmission-attempt"),
        update_router_advertisement: parse_router_advertisement(client),
        update_server: has_leaf(client, "update-server"),
        use_ra_prefix: has_leaf(client, "use-ra-prefix"),
        vendor_id: value("vendor-id"),
        prefix_delegating: child_block(client, "prefix-delegating").map(|block| PrefixDelegating {
            preferred_prefix_length: arg_of(block, "preferred-prefix-length").map(str::to_string),
            sub_prefix_length: arg_of(block, "sub-prefix-length").map(str::to_string),
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::interfaces::interfaces;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn extracts_dhcp_clients() {
        let ifaces = interfaces(&juniper::parse_braces(
            r#"
interfaces {
    ge-0/0/0 {
        unit 0 {
            family inet {
                dhcp-client {
                    client-identifier {
                        hardware-type 1;
                        user-id {
                            ascii host1;
                        }
                        use-interface-description device;
                        prefix {
                            host-name;
                            routing-instance-name;
                        }
                    }
                    force-discover;
                    lease-time infinite;
                    no-dns-install;
                    no-dns-propagation;
                    options no-hostname;
                    retransmission-attempt 5;
                    retransmission-interval 4;
                    server-address 192.0.2.1;
                    update-server;
                    vendor-id acme;
                }
            }
        }
        unit 1 {
            family inet {
                dhcp {
                    client-identifier ascii abc;
                    lease-time 3600;
                    retransmission-attempts 3;
                }
            }
        }
        unit 2 {
            family inet {
                dhcp {
                    client-identifier {
                        user-id ascii u1;
                        prefix [ host-name routing-instance-name ];
                    }
                }
            }
        }
    }
}
"#,
        ));
        let units = &ifaces[0].units;
        let client = units[0].family_settings[0].dhcp_client.as_ref().unwrap();
        let identifier = client.client_identifier.as_ref().unwrap();
        assert_eq!(identifier.hardware_type.as_deref(), Some("1"));
        assert_eq!(identifier.user_id_ascii.as_deref(), Some("host1"));
        assert_eq!(identifier.use_interface_description.as_deref(), Some("device"));
        assert_eq!(identifier.prefix, ["host-name", "routing-instance-name"]);
        assert!(identifier.ascii.is_none() && identifier.user_id_hexadecimal.is_none());
        assert!(client.force_discover && client.no_dns_install && client.options_no_hostname && client.update_server);
        assert!(client.no_dns_propagation);
        assert_eq!(client.lease_time.as_deref(), Some("infinite"));
        assert_eq!(client.retransmission_attempt.as_deref(), Some("5"));
        assert_eq!(client.retransmission_interval.as_deref(), Some("4"));
        assert_eq!(client.server_address.as_deref(), Some("192.0.2.1"));
        assert_eq!(client.vendor_id.as_deref(), Some("acme"));
        assert!(units[0].family_settings[0].dhcp.is_none());

        let dhcp = units[1].family_settings[0].dhcp.as_ref().unwrap();
        assert_eq!(dhcp.client_identifier.as_ref().unwrap().ascii.as_deref(), Some("abc"));
        assert_eq!(dhcp.lease_time.as_deref(), Some("3600"));
        assert_eq!(dhcp.retransmission_attempt.as_deref(), Some("3"));
        assert!(!dhcp.force_discover && dhcp.server_address.is_none());

        let other = units[2].family_settings[0].dhcp.as_ref().unwrap();
        let identifier = other.client_identifier.as_ref().unwrap();
        assert_eq!(identifier.user_id_ascii.as_deref(), Some("u1"));
        assert_eq!(identifier.prefix, ["host-name", "routing-instance-name"]);
    }

    #[test]
    fn extracts_the_dhcpv6_client() {
        let ifaces = interfaces(&juniper::parse_braces(
            r#"
interfaces {
    ge-0/0/1 {
        unit 0 {
            family inet6 {
                dhcpv6-client {
                    client-ia-type {
                        ia-na;
                        ia-pd;
                    }
                    client-identifier duid-type duid-ll;
                    client-type stateful;
                    interface-identifier id1;
                    rapid-commit;
                    req-option dns-server;
                    req-option ntp-server;
                    retransmission-attempt 6;
                    update-router-advertisement {
                        interface ge-0/0/2.0 {
                            prefix-identifier 1;
                            interface-identifier id2;
                        }
                    }
                    update-server;
                    use-ra-prefix;
                    vendor-id acme:42;
                    prefix-delegating {
                        preferred-prefix-length 48;
                        sub-prefix-length 64;
                    }
                }
            }
        }
        unit 1 {
            family inet6 {
                dhcpv6-client {
                    client-ia-type ia-pd;
                    update-router-advertisement interface ge-0/0/3.0;
                }
            }
        }
        unit 2 {
            family inet6 {
                address 2001:db8::1/64;
            }
        }
    }
}
"#,
        ));
        let units = &ifaces[0].units;
        let client = units[0].family_settings[0].dhcpv6_client.as_ref().unwrap();
        assert_eq!(client.client_ia_type, ["ia-na", "ia-pd"]);
        assert_eq!(client.client_identifier_duid_type.as_deref(), Some("duid-ll"));
        assert_eq!(client.client_type.as_deref(), Some("stateful"));
        assert_eq!(client.interface_identifier.as_deref(), Some("id1"));
        assert!(client.rapid_commit && client.update_server && client.use_ra_prefix);
        assert_eq!(client.req_options, ["dns-server", "ntp-server"]);
        assert_eq!(client.retransmission_attempt.as_deref(), Some("6"));
        let advertisement = &client.update_router_advertisement[0];
        assert_eq!(advertisement.name, "ge-0/0/2.0");
        assert_eq!(advertisement.prefix_identifier.as_deref(), Some("1"));
        assert_eq!(advertisement.interface_identifier.as_deref(), Some("id2"));
        assert_eq!(client.vendor_id.as_deref(), Some("acme:42"));
        let delegating = client.prefix_delegating.as_ref().unwrap();
        assert_eq!(delegating.preferred_prefix_length.as_deref(), Some("48"));
        assert_eq!(delegating.sub_prefix_length.as_deref(), Some("64"));

        let small = units[1].family_settings[0].dhcpv6_client.as_ref().unwrap();
        assert_eq!(small.client_ia_type, ["ia-pd"]);
        assert_eq!(small.update_router_advertisement[0].name, "ge-0/0/3.0");
        assert!(small.update_router_advertisement[0].prefix_identifier.is_none());
        assert!(small.prefix_delegating.is_none() && !small.rapid_commit && small.req_options.is_empty());
        assert!(units[2].family_settings[0].dhcpv6_client.is_none());
    }
}
