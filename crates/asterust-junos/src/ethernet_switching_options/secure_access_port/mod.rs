//! `secure-access-port`
//! `ethernet-switching-options { secure-access-port { ... } }`.
//!
//! The port security of switches that use the original CLI: the DHCP snooping files, the per-interface settings
//! (allowed MAC addresses, trust, MAC limit, static bindings) and the per-VLAN settings (dynamic ARP inspection, DHCP
//! snooping, option 82, FIP snooping, source guards, MAC move limit). Switches with the Enhanced Layer 2 Software
//! configure the VLAN settings in `vlans <name> forwarding-options dhcp-security` and `fip-security`.
//!
//! # See also
//!
//! - [secure-access-port](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/secure-access-port-port-security.html)
//! - [dhcp-snooping-file](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcp-snooping-file-edit-ethernet-switching-options-port-security-ex-series.html)
//! - [dhcpv6-snooping-file](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dhcpv6-snooping-file-edit-system-processess-dhcp-service.html)
//! - [location](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/location-edit-ethernet-switching-options-port-security-ex-series.html)
//! - [timeout](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/timeout-edit-ethernet-switching-options-port-security-ex-series.html)
//! - [write-interval](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/write-interval-edit-ethernet-switching-options-port-security-ex-series.html)
//! - [Example: Configuring an FCoE Transit Switch](https://networkingdocs.hpe.com/documentation/us/en/software/junos/fcoe-ex/topics/example/fip-snooping-priority-flow-control-on-fcoe.html), for the example behind the test

mod interface;
mod vlan;

pub use interface::{SecureAccessInterface, SecureStaticBinding};
pub use vlan::{SecureAccessVlan, SecureCircuitId, SecureExamineFip, SecureOption82, SecureRemoteId};

use crate::{arg_of, child_block, statement_words, value_after};
use asterust::config::ConfigLine;
use interface::parse_interfaces;
use vlan::parse_vlans;

/// A `dhcp-snooping-file` or `dhcpv6-snooping-file`: where the DHCP snooping database is saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SnoopingFile {
    /// A local path or a remote URL.
    pub location: Option<String>,
    /// Seconds to wait for the file to be written.
    pub timeout: Option<String>,
    /// Seconds between writes.
    pub write_interval: Option<String>,
}

/// `<keyword> <limit> action <action>;` of `mac-limit` and `mac-move-limit`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureAccessLimit {
    pub limit: Option<String>,
    /// `drop`, `log`, `none` or `shutdown`.
    pub action: Option<String>,
}

/// The `secure-access-port` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SecureAccessPort {
    pub dhcp_snooping_file: Option<SnoopingFile>,
    pub dhcpv6_snooping_file: Option<SnoopingFile>,
    pub interfaces: Vec<SecureAccessInterface>,
    pub vlans: Vec<SecureAccessVlan>,
}

pub(super) fn limit(parent: &ConfigLine, keyword: &str) -> Option<SecureAccessLimit> {
    let words = statement_words(parent, keyword)?;
    Some(SecureAccessLimit {
        limit: words
            .first()
            .filter(|word| **word != "action")
            .map(|word| word.to_string()),
        action: value_after(&words, "action"),
    })
}

fn snooping_file(secure: &ConfigLine, keyword: &str) -> Option<SnoopingFile> {
    child_block(secure, keyword).map(|file| SnoopingFile {
        location: arg_of(file, "location").map(str::to_string),
        timeout: arg_of(file, "timeout").map(str::to_string),
        write_interval: arg_of(file, "write-interval").map(str::to_string),
    })
}

pub(super) fn parse_secure_access_port(secure: &ConfigLine) -> SecureAccessPort {
    SecureAccessPort {
        dhcp_snooping_file: snooping_file(secure, "dhcp-snooping-file"),
        dhcpv6_snooping_file: snooping_file(secure, "dhcpv6-snooping-file"),
        interfaces: parse_interfaces(secure),
        vlans: parse_vlans(secure),
    }
}

#[cfg(test)]
mod tests {
    use crate::ethernet_switching_options::ethernet_switching_options;
    use asterust::config::juniper;

    fn secure(body: &str) -> super::SecureAccessPort {
        ethernet_switching_options(&juniper::parse_braces(&format!(
            "ethernet-switching-options {{\n    secure-access-port {{\n{body}\n    }}\n}}\n"
        )))
        .unwrap()
        .secure_access_port
        .unwrap()
    }

    // Adapted from the Converged Networks (LAN and SAN) User Guide for EX Series Switches, Example: Configuring an
    // FCoE Transit Switch (the `ethernet-switching-options` results); see the README "Sources".
    #[test]
    fn reads_the_guide_fip_snooping() {
        let secure = secure(
            r#"
        interface xe-0/0/30.0 {
            fcoe-trusted;
        }
        vlan fcoe-vlan {
            examine-fip {
                fc-map 0x0EFC03;
            }
        }
"#,
        );
        assert_eq!(secure.interfaces.len(), 1);
        assert_eq!(secure.interfaces[0].name, "xe-0/0/30.0");
        assert_eq!(secure.interfaces[0].fcoe_trusted, Some(true));
        assert_eq!(secure.vlans.len(), 1);
        assert_eq!(secure.vlans[0].name, "fcoe-vlan");
        let fip = secure.vlans[0].examine_fip.as_ref().unwrap();
        assert_eq!(fip.fc_map.as_deref(), Some("0x0EFC03"));
        assert!(!fip.examine_vn2vn && fip.beacon_period.is_none());
        assert!(secure.dhcp_snooping_file.is_none() && secure.dhcpv6_snooping_file.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_snooping_files() {
        let secure = secure(
            r#"
        dhcp-snooping-file {
            location /var/tmp/snoop.db;
            timeout 600;
            write-interval 3600;
        }
        dhcpv6-snooping-file {
            location "ftp://192.0.2.5/snoop6.db";
        }
"#,
        );
        let file = secure.dhcp_snooping_file.unwrap();
        assert_eq!(file.location.as_deref(), Some("/var/tmp/snoop.db"));
        assert_eq!(
            (file.timeout.as_deref(), file.write_interval.as_deref()),
            (Some("600"), Some("3600"))
        );
        let file = secure.dhcpv6_snooping_file.unwrap();
        assert_eq!(file.location.as_deref(), Some("ftp://192.0.2.5/snoop6.db"));
        assert!(file.timeout.is_none());
    }
}
