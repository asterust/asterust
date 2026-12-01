//! `probe-server`
//! `services { rpm { probe-server { ... } } }`.
//!
//! The receiver of RPM probes, per protocol.
//!
//! # See also
//!
//! - [probe-server](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/probe-server-edit-services.html)
//! - [icmp](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/icmp-edit-services-rpm.html)
//! - [tcp](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/tcp-edit-services.html)
//! - [udp](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/udp-edit-services.html)
//! - [port (RPM)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/port-edit-services-rpm.html)
//! - [destination-interface](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/destination-interface-edit-services.html)
//! - [Configuring RPM Receiver Servers](https://networkingdocs.hpe.com/documentation/us/en/software/junos/flow-monitoring/topics/task/rpm-receiver-servers.html), for the values
//! - [Examples: Configuring Real-Time Performance Monitoring on MX, M, T and PTX Series Routers](https://networkingdocs.hpe.com/documentation/us/en/software/junos/flow-monitoring/topics/example/real-time-performance-monitoring-configuring.html), for the example behind the test

use crate::{arg_of, child_block};
use asterust::config::ConfigLine;

/// The `icmp`, `tcp` or `udp` statement of `probe-server`. `icmp` has no port.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmProbeServerProtocol {
    /// Not available on PTX Series routers or Junos OS Evolved.
    pub destination_interface: Option<String>,
    /// `7` or `49160` through `65535`.
    pub port: Option<String>,
}

/// The `probe-server` statement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RpmProbeServer {
    pub icmp: Option<RpmProbeServerProtocol>,
    pub tcp: Option<RpmProbeServerProtocol>,
    pub udp: Option<RpmProbeServerProtocol>,
}

fn protocol(server: &ConfigLine, name: &str) -> Option<RpmProbeServerProtocol> {
    child_block(server, name).map(|block| RpmProbeServerProtocol {
        destination_interface: arg_of(block, "destination-interface").map(str::to_string),
        port: arg_of(block, "port").map(str::to_string),
    })
}

pub(super) fn parse_probe_server(server: &ConfigLine) -> RpmProbeServer {
    RpmProbeServer {
        icmp: protocol(server, "icmp"),
        tcp: protocol(server, "tcp"),
        udp: protocol(server, "udp"),
    }
}

#[cfg(test)]
mod tests {
    use crate::services::services;
    use asterust::config::juniper;

    // Adapted from the Monitoring, Sampling, and Collection Services Interfaces User Guide, Examples: Configuring
    // Real-Time Performance Monitoring on MX, M, T and PTX Series Routers (the `probe-server` and `probe-limit` of the
    // first `[edit services rpm]` block, with the missing semicolons added); see the README "Sources".
    #[test]
    fn reads_the_guide_probe_server() {
        let rpm = services(&juniper::parse_braces(
            r#"
services {
    rpm {
        probe-server {
            tcp {
                destination-interface lt-0/0/0.0;
                port 50000;
            }
            udp {
                destination-interface lt-0/0/0.0;
                port 50001;
            }
        }
        probe-limit 200;
    }
}
"#,
        ))
        .unwrap()
        .rpm
        .unwrap();
        let server = rpm.probe_server.unwrap();
        let tcp = server.tcp.unwrap();
        assert_eq!(tcp.destination_interface.as_deref(), Some("lt-0/0/0.0"));
        assert_eq!(tcp.port.as_deref(), Some("50000"));
        assert_eq!(server.udp.unwrap().port.as_deref(), Some("50001"));
        assert!(server.icmp.is_none());
        assert_eq!(rpm.probe_limit.as_deref(), Some("200"));
        assert!(rpm.probes.is_empty() && rpm.bgp.is_none() && rpm.traceoptions.is_none());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_icmp_and_the_traceoptions() {
        let rpm = services(&juniper::parse_braces(
            r#"
services {
    rpm {
        probe-server {
            icmp {
                destination-interface ms-1/0/0.1;
            }
        }
        traceoptions {
            file rpm.log size 1m files 3 world-readable;
            flag all;
            level info;
            no-remote-trace;
        }
    }
}
"#,
        ))
        .unwrap()
        .rpm
        .unwrap();
        let icmp = rpm.probe_server.unwrap().icmp.unwrap();
        assert_eq!(icmp.destination_interface.as_deref(), Some("ms-1/0/0.1"));
        assert_eq!(icmp.port, None);
        let trace = rpm.traceoptions.unwrap();
        assert_eq!(trace.file.as_deref(), Some("rpm.log"));
        assert_eq!(trace.size.as_deref(), Some("1m"));
        assert_eq!(trace.files.as_deref(), Some("3"));
        assert_eq!(trace.world_readable, Some(true));
        assert_eq!(trace.level.as_deref(), Some("info"));
        assert!(trace.no_remote_trace);
        assert_eq!(trace.flags[0].name, "all");
        assert_eq!(rpm.probe_limit, None);
    }
}
