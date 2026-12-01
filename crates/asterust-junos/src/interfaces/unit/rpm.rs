//! `rpm`
//! `interfaces { <name> { unit <n> { rpm { ... } } } }`.
//!
//! Marks a logical interface as an endpoint of real-time performance monitoring: a TWAMP client or server, or an RPM
//! client or server.
//!
//! # See also
//!
//! - [rpm (Interfaces)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rpm-edit-interfaces.html)
//! - [twamp-server](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/twamp-server-edit-interfaces.html)
//! - [client-delegate-probes](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/client-delegate-probes-edit-interfaces.html)
//! - [Example: Configuring TWAMP Client and Server on MX Series Routers](https://networkingdocs.hpe.com/documentation/us/en/software/junos/flow-monitoring/topics/example/configuring-twamp.html), for the example behind the test

use crate::statement_words;
use asterust::config::ConfigLine;

/// The `rpm` statement of a logical interface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct UnitRpm {
    pub client: bool,
    pub server: bool,
    pub twamp_client: bool,
    pub twamp_server: bool,
    pub client_delegate_probes: bool,
}

pub(super) fn parse_rpm(unit: &ConfigLine) -> Option<UnitRpm> {
    // Written `rpm twamp-client;` on one line or with a child per keyword.
    let words = statement_words(unit, "rpm")?;
    let has = |keyword: &str| words.contains(&keyword);
    Some(UnitRpm {
        client: has("client"),
        server: has("server"),
        twamp_client: has("twamp-client"),
        twamp_server: has("twamp-server"),
        client_delegate_probes: has("client-delegate-probes"),
    })
}

#[cfg(test)]
mod tests {
    use crate::interfaces::interfaces;
    use asterust::config::juniper;

    // Adapted from the Monitoring, Sampling, and Collection Services Interfaces User Guide, Example: Configuring TWAMP
    // Client and Server on MX Series Routers (the `show interfaces` output of both routers); see the README "Sources".
    #[test]
    fn reads_the_guide_twamp_units() {
        let ifaces = interfaces(&juniper::parse_braces(
            r#"
interfaces {
    si-4/1/0 {
        unit 0 {
            family inet;
        }
        unit 10 {
            rpm twamp-client;
            family inet {
                address 10.60.60.1/32;
            }
        }
    }
    si-2/1/0 {
        unit 0 {
            family inet;
        }
        unit 10 {
            rpm twamp-server;
            family inet {
                address 10.70.70.1/32;
            }
        }
    }
}
"#,
        ));
        let client = ifaces[0].units[1].rpm.as_ref().unwrap();
        assert!(client.twamp_client && !client.twamp_server && !client.client && !client.server);
        assert!(ifaces[0].units[0].rpm.is_none());
        let server = ifaces[1].units[1].rpm.as_ref().unwrap();
        assert!(server.twamp_server && !server.twamp_client);
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_the_block_form_and_the_other_keywords() {
        let ifaces = interfaces(&juniper::parse_braces(
            r#"
interfaces {
    ge-0/0/0 {
        unit 0 {
            rpm {
                client;
                client-delegate-probes;
            }
        }
        unit 1 {
            rpm server;
        }
    }
}
"#,
        ));
        let first = ifaces[0].units[0].rpm.as_ref().unwrap();
        assert!(first.client && first.client_delegate_probes && !first.server);
        let second = ifaces[0].units[1].rpm.as_ref().unwrap();
        assert!(second.server && !second.client && !second.client_delegate_probes);
    }
}
