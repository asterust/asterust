//! `dns`
//! `system { services { dns { ... } } }`.
//!
//! # See also
//!
//! - [dns (System Services)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-edit-dns.html)
//! - [dnssec](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-edit-dnssec.html)
//! - [forward-only (DNS)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/forward-only-edit-system.html)

use crate::protocols::traceoptions::{parse_traceoptions, Traceoptions};
use crate::{active_children, arg_of, args_of, child_block, has_leaf, list_values, named_children, value_after};
use asterust::config::ConfigLine;

/// A `domain <name>` of a DNS proxy view, or a `default-domain <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DnsDomain {
    pub name: String,
    /// Only the queries are forwarded; the device does not acquire public addresses.
    pub forward_only: bool,
    pub forwarders: Vec<String>,
}

/// A `view <name>` of a DNS proxy.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DnsView {
    pub name: String,
    pub domains: Vec<DnsDomain>,
    pub match_clients: Vec<String>,
}

/// A `cache <hostname> inet <address>` entry of a DNS proxy.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DnsCacheEntry {
    pub hostname: String,
    pub address: String,
}

/// The `dns-proxy` block.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DnsProxy {
    pub cache: Vec<DnsCacheEntry>,
    pub default_domains: Vec<DnsDomain>,
    pub interfaces: Vec<String>,
    /// `Some(true)` for `enable`, `Some(false)` for `disable`, from `propogate-setting` (sic).
    pub propagate_setting: Option<bool>,
    pub views: Vec<DnsView>,
}

/// The `dnssec` block.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Dnssec {
    pub disable: bool,
    /// From `dlv { domain-name <name> trusted-anchor <anchor>; }`.
    pub dlv_domain_name: Option<String>,
    pub dlv_trusted_anchor: Option<String>,
    pub secure_domains: Vec<String>,
    /// The `key` entries of `trusted-keys`.
    pub trusted_keys: Vec<String>,
    /// The `load-key-file` URLs of `trusted-keys`.
    pub trusted_key_files: Vec<String>,
    pub forwarders: Vec<String>,
    pub max_cache_ttl: Option<String>,
    pub max_ncache_ttl: Option<String>,
    pub traceoptions: Option<Traceoptions>,
}

/// The `system services dns` settings.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Dns {
    pub proxy: Option<DnsProxy>,
    pub dnssec: Option<Dnssec>,
}

fn forwarders(block: &ConfigLine) -> Vec<String> {
    // Written as `forwarders 192.0.2.1;`, `forwarders [ ... ];` or `forwarders { 192.0.2.1; }`.
    let mut found: Vec<String> = args_of(block, "forwarders").into_iter().flat_map(list_values).collect();
    if let Some(list) = child_block(block, "forwarders") {
        found.extend(active_children(list).map(|address| address.text.clone()));
    }
    found
}

fn parse_domain(name: &str, domain: &ConfigLine) -> DnsDomain {
    DnsDomain {
        name: name.to_string(),
        forward_only: has_leaf(domain, "forward-only"),
        forwarders: forwarders(domain),
    }
}

fn parse_proxy(proxy: &ConfigLine) -> DnsProxy {
    DnsProxy {
        cache: args_of(proxy, "cache")
            .into_iter()
            .filter_map(|arg| {
                let mut words = arg.split_whitespace();
                let hostname = words.next()?.to_string();
                (words.next()? == "inet").then_some(())?;
                Some(DnsCacheEntry {
                    hostname,
                    address: words.next()?.to_string(),
                })
            })
            .collect(),
        default_domains: named_children(proxy, "default-domain")
            .map(|(name, domain)| parse_domain(name, domain))
            .collect(),
        interfaces: args_of(proxy, "interface").into_iter().flat_map(list_values).collect(),
        propagate_setting: arg_of(proxy, "propogate-setting")
            .or_else(|| arg_of(proxy, "propagate-setting"))
            .map(|setting| setting == "enable"),
        views: named_children(proxy, "view")
            .map(|(name, view)| DnsView {
                name: name.to_string(),
                domains: named_children(view, "domain")
                    .map(|(name, domain)| parse_domain(name, domain))
                    .collect(),
                match_clients: args_of(view, "match-clients")
                    .into_iter()
                    .flat_map(list_values)
                    .collect(),
            })
            .collect(),
    }
}

fn parse_dnssec(dnssec: &ConfigLine) -> Dnssec {
    // `domain-name <name> trusted-anchor <anchor>;` may be written on one line.
    let dlv_words: Vec<&str> = child_block(dnssec, "dlv")
        .map(|dlv| active_children(dlv).flat_map(|c| c.text.split_whitespace()).collect())
        .unwrap_or_default();
    let keys = child_block(dnssec, "trusted-keys");
    let key_values = |keyword: &str| -> Vec<String> {
        keys.map(|k| args_of(k, keyword).into_iter().map(str::to_string).collect())
            .unwrap_or_default()
    };
    Dnssec {
        disable: has_leaf(dnssec, "disable"),
        dlv_domain_name: value_after(&dlv_words, "domain-name"),
        dlv_trusted_anchor: value_after(&dlv_words, "trusted-anchor"),
        secure_domains: args_of(dnssec, "secure-domains")
            .into_iter()
            .flat_map(list_values)
            .collect(),
        trusted_keys: key_values("key"),
        trusted_key_files: key_values("load-key-file"),
        forwarders: forwarders(dnssec),
        max_cache_ttl: arg_of(dnssec, "max-cache-ttl").map(str::to_string),
        max_ncache_ttl: arg_of(dnssec, "max-ncache-ttl").map(str::to_string),
        traceoptions: parse_traceoptions(dnssec),
    }
}

pub(super) fn parse_dns(dns: &ConfigLine) -> Dns {
    Dns {
        proxy: child_block(dns, "dns-proxy").map(parse_proxy),
        dnssec: child_block(dns, "dnssec").map(parse_dnssec),
    }
}

#[cfg(test)]
mod tests {
    use crate::system::system;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn extracts_the_dns_proxy() {
        let dns = system(&juniper::parse_braces(
            r#"
system {
    services {
        dns {
            dns-proxy {
                cache gw.example.net inet 192.0.2.1;
                default-domain example.net {
                    forwarders 192.0.2.53;
                }
                interface [ ge-0/0/0.0 ge-0/0/1.0 ];
                propogate-setting enable;
                view corp {
                    domain corp.example.net {
                        forward-only;
                        forwarders 198.51.100.53;
                    }
                    match-clients 10.0.0.0/8;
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
        .dns
        .unwrap();
        let proxy = dns.proxy.unwrap();
        assert_eq!(proxy.cache[0].hostname, "gw.example.net");
        assert_eq!(proxy.cache[0].address, "192.0.2.1");
        assert_eq!(proxy.default_domains[0].name, "example.net");
        assert_eq!(proxy.default_domains[0].forwarders, ["192.0.2.53"]);
        assert!(!proxy.default_domains[0].forward_only);
        assert_eq!(proxy.interfaces, ["ge-0/0/0.0", "ge-0/0/1.0"]);
        assert_eq!(proxy.propagate_setting, Some(true));
        let view = &proxy.views[0];
        assert_eq!(view.name, "corp");
        assert_eq!(view.match_clients, ["10.0.0.0/8"]);
        assert!(view.domains[0].forward_only);
        assert_eq!(view.domains[0].forwarders, ["198.51.100.53"]);
        assert!(dns.dnssec.is_none());
    }

    #[test]
    fn extracts_dnssec() {
        let dnssec = system(&juniper::parse_braces(
            r#"
system {
    services {
        dns {
            dnssec {
                dlv {
                    domain-name dlv.example.net trusted-anchor anchor1;
                }
                secure-domains example.net;
                trusted-keys {
                    key "example.net. 257 3 8 AwEAAb";
                    load-key-file https://keys.example.net/root.key;
                }
                forwarders {
                    192.0.2.53;
                    192.0.2.54;
                }
                max-cache-ttl 3600;
                max-ncache-ttl 600;
                traceoptions {
                    file dnssec.log;
                    flag all;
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
        .dns
        .unwrap()
        .dnssec
        .unwrap();
        assert!(!dnssec.disable);
        assert_eq!(dnssec.dlv_domain_name.as_deref(), Some("dlv.example.net"));
        assert_eq!(dnssec.dlv_trusted_anchor.as_deref(), Some("anchor1"));
        assert_eq!(dnssec.secure_domains, ["example.net"]);
        assert_eq!(dnssec.trusted_keys, ["example.net. 257 3 8 AwEAAb"]);
        assert_eq!(dnssec.trusted_key_files, ["https://keys.example.net/root.key"]);
        assert_eq!(dnssec.forwarders, ["192.0.2.53", "192.0.2.54"]);
        assert_eq!(dnssec.max_cache_ttl.as_deref(), Some("3600"));
        assert_eq!(dnssec.max_ncache_ttl.as_deref(), Some("600"));
        assert_eq!(dnssec.traceoptions.unwrap().file.as_deref(), Some("dnssec.log"));
    }

    #[test]
    fn no_dns_is_none() {
        let services = system(&juniper::parse_braces(
            "system {\n    services {\n        telnet;\n    }\n}\n",
        ))
        .unwrap()
        .services
        .unwrap();
        assert!(services.dns.is_none());
    }
}
