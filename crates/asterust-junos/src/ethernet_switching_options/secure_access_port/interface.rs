//! `interface`
//! `secure-access-port { interface (all | <name>) { ... } }`.
//!
//! # See also
//!
//! - [interface (Access Port Security)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-port-security.html)
//! - [allowed-mac](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/allowed-mac-port-security.html)
//! - [dhcp-trusted](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcp-trusted-port-security.html)
//! - [fcoe-trusted](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/fcoe-trusted-edit-ethernet-switching-options.html)
//! - [mac-limit](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-limit-port-security.html)
//! - [no-allowed-mac-log](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-allowed-mac-log-edit-ethernet-switching-options-port-security.html)
//! - [persistent-learning](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/persistent-mac-learning-edit-ethernet-switching-options.html)
//! - [static-ip](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-ip-edit-ethernet-switching-options-port-security.html)
//! - [static-ipv6](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/static-ipv6-edit-vlans-dhcp-security.html)
//! - [vlan (static IP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/vlan-edit-ethernet-switching-options-static-ip-port-security.html)
//! - [mac (static IP)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/mac-edit-ethernet-switching-options-port-security.html)
//! - [voip-mac-exclusive](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/voip-mac-exclusive-edit-ethernet-switching-options-secure-access-port.html)

use super::{limit, SecureAccessLimit};
use crate::{active_children, has_leaf, list_values, named_children, split_name, toggle, value_after};
use asterust::config::ConfigLine;

/// A `static-ip` or `static-ipv6` binding of an interface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureStaticBinding {
    pub address: String,
    pub vlan: Option<String>,
    pub mac: Option<String>,
}

/// An `interface` of `secure-access-port`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureAccessInterface {
    /// The interface name or `all`.
    pub name: String,
    /// The only MAC addresses allowed on the interface.
    pub allowed_macs: Vec<String>,
    /// `Some(true)` for `dhcp-trusted`, `Some(false)` for `no-dhcp-trusted`.
    pub dhcp_trusted: Option<bool>,
    /// `Some(true)` for `fcoe-trusted`, `Some(false)` for `no-fcoe-trusted`.
    pub fcoe_trusted: Option<bool>,
    pub mac_limit: Option<SecureAccessLimit>,
    pub no_allowed_mac_log: bool,
    pub persistent_learning: bool,
    pub static_ips: Vec<SecureStaticBinding>,
    pub static_ipv6s: Vec<SecureStaticBinding>,
    pub voip_mac_exclusive: bool,
}

/// `allowed-mac { <address>; ... }`, `allowed-mac <address>;` and `allowed-mac [ <address> ... ];`.
fn allowed_macs(interface: &ConfigLine) -> Vec<String> {
    let mut found = Vec::new();
    for child in active_children(interface) {
        let own = if child.text == "allowed-mac" {
            Some("")
        } else {
            child.arg("allowed-mac")
        };
        let Some(own) = own else { continue };
        let words: Vec<&str> = std::iter::once(own)
            .chain(active_children(child).map(|grandchild| grandchild.text.as_str()))
            .collect();
        found.extend(list_values(&words.join(" ")));
    }
    found
}

fn bindings(interface: &ConfigLine, keyword: &str) -> Vec<SecureStaticBinding> {
    named_children(interface, keyword)
        .map(|(arg, binding)| {
            let (address, rest) = split_name(arg);
            let words: Vec<&str> = rest
                .split_whitespace()
                .chain(active_children(binding).flat_map(|child| child.text.split_whitespace()))
                .collect();
            SecureStaticBinding {
                address: address.to_string(),
                vlan: value_after(&words, "vlan"),
                mac: value_after(&words, "mac"),
            }
        })
        .collect()
}

pub(super) fn parse_interfaces(secure: &ConfigLine) -> Vec<SecureAccessInterface> {
    named_children(secure, "interface")
        .map(|(name, interface)| SecureAccessInterface {
            name: split_name(name).0.to_string(),
            allowed_macs: allowed_macs(interface),
            dhcp_trusted: toggle(interface, "dhcp-trusted"),
            fcoe_trusted: toggle(interface, "fcoe-trusted"),
            mac_limit: limit(interface, "mac-limit"),
            no_allowed_mac_log: has_leaf(interface, "no-allowed-mac-log"),
            persistent_learning: has_leaf(interface, "persistent-learning"),
            static_ips: bindings(interface, "static-ip"),
            static_ipv6s: bindings(interface, "static-ipv6"),
            voip_mac_exclusive: has_leaf(interface, "voip-mac-exclusive"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_interface_statements() {
        let secure = ethernet_switching_options(&juniper::parse_braces(
            r#"
ethernet-switching-options {
    secure-access-port {
        interface all {
            no-dhcp-trusted;
            mac-limit 5 action shutdown;
        }
        interface ge-0/0/1.0 {
            allowed-mac {
                00:11:22:33:44:55;
                00:11:22:33:44:66;
            }
            dhcp-trusted;
            no-fcoe-trusted;
            mac-limit 10 {
                action drop;
            }
            no-allowed-mac-log;
            persistent-learning;
            static-ip 192.0.2.7 {
                vlan v10;
                mac 00:aa:bb:cc:dd:ee;
            }
            static-ipv6 2001:db8::7 {
                vlan v10;
                mac 00:aa:bb:cc:dd:ef;
            }
            voip-mac-exclusive;
        }
        interface ge-0/0/2.0 {
            allowed-mac [ 00:01:02:03:04:05 00:01:02:03:04:06 ];
            static-ip 192.0.2.8 mac 00:aa:bb:cc:dd:01;
        }
    }
}
"#,
        ))
        .unwrap()
        .secure_access_port
        .unwrap();
        assert_eq!(secure.interfaces.len(), 3);
        let all = &secure.interfaces[0];
        assert_eq!((all.name.as_str(), all.dhcp_trusted), ("all", Some(false)));
        let limit = all.mac_limit.as_ref().unwrap();
        assert_eq!(
            (limit.limit.as_deref(), limit.action.as_deref()),
            (Some("5"), Some("shutdown"))
        );
        let port = &secure.interfaces[1];
        assert_eq!(port.allowed_macs, ["00:11:22:33:44:55", "00:11:22:33:44:66"]);
        assert_eq!((port.dhcp_trusted, port.fcoe_trusted), (Some(true), Some(false)));
        let limit = port.mac_limit.as_ref().unwrap();
        assert_eq!(
            (limit.limit.as_deref(), limit.action.as_deref()),
            (Some("10"), Some("drop"))
        );
        assert!(port.no_allowed_mac_log && port.persistent_learning && port.voip_mac_exclusive);
        assert_eq!(port.static_ips[0].address, "192.0.2.7");
        assert_eq!(port.static_ips[0].vlan.as_deref(), Some("v10"));
        assert_eq!(port.static_ips[0].mac.as_deref(), Some("00:aa:bb:cc:dd:ee"));
        assert_eq!(port.static_ipv6s[0].address, "2001:db8::7");
        let line = &secure.interfaces[2];
        assert_eq!(line.allowed_macs, ["00:01:02:03:04:05", "00:01:02:03:04:06"]);
        assert_eq!(line.static_ips[0].mac.as_deref(), Some("00:aa:bb:cc:dd:01"));
        assert!(line.static_ips[0].vlan.is_none() && line.mac_limit.is_none() && line.dhcp_trusted.is_none());
    }
}
