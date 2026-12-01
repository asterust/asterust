//! `applications`
//! `applications { ... }`.
//!
//! The applications that match traffic by protocol and port, EtherType, ICMP type or RPC program, and the sets
//! that group them. DCBX advertises them through `policy-options application-maps`.
//!
//! # See also
//!
//! - [applications (QFX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/applications-edit-qfx-series.html)
//! - [applications (Services ALGs)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/applications-edit.html)
//! - [application (Applications)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/application-edit-applications-srx.html)
//! - [application](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/application-edit-applications.html)
//! - [application-set](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/application-set-edit-applications.html)
//! - [Example: Configuring DCBX Application Protocol TLV Exchange](https://networkingdocs.hpe.com/documentation/us/en/software/junos/traffic-mgmt-qfx/topics/example/dcbx-application-tlv-exchange-configuring.html), for the examples behind the tests

mod application;

pub use application::{Application, ApplicationTerm};

use crate::{args_of, named_children, top_level};
use application::parse_application;
use asterust::config::Config;

/// An `application-set <name>`: the applications it groups.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApplicationSet {
    pub name: String,
    pub applications: Vec<String>,
}

/// The top-level `applications` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Applications {
    pub applications: Vec<Application>,
    pub application_sets: Vec<ApplicationSet>,
}

/// Returns the `applications` block, or `None` if there is none.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::applications::applications;
///
/// let config = juniper::parse_braces(
///     "applications {\n    application iSCSI {\n        protocol tcp;\n        destination-port 3260;\n    }\n}\n",
/// );
/// let applications = applications(&config).unwrap();
/// assert_eq!(applications.applications[0].destination_port.as_deref(), Some("3260"));
/// ```
pub fn applications(config: &Config) -> Option<Applications> {
    let root = top_level(config, "applications")?;
    Some(Applications {
        applications: named_children(root, "application")
            .map(|(name, line)| parse_application(name, line))
            .collect(),
        application_sets: named_children(root, "application-set")
            .map(|(name, set)| ApplicationSet {
                name: name.to_string(),
                applications: args_of(set, "application").into_iter().map(str::to_string).collect(),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    // Adapted from the Traffic Management User Guide (QFX Series Switches and EX4600 Switches), Example: Configuring DCBX
    // Application Protocol TLV Exchange (the `show applications` output); see the README "Sources".
    #[test]
    fn reads_the_guide_applications() {
        let applications = applications(&juniper::parse_braces(
            r#"
applications {
    application iSCSI {
        protocol tcp;
        destination-port 3260;
    }
    application fcoe {
        ether-type 0x8906;
    }
    application ptp {
        ether-type 0x88F7;
    }
}
"#,
        ))
        .unwrap();
        assert_eq!(applications.applications.len(), 3);
        let iscsi = &applications.applications[0];
        assert_eq!(iscsi.name, "iSCSI");
        assert_eq!(iscsi.protocol.as_deref(), Some("tcp"));
        assert_eq!(iscsi.destination_port.as_deref(), Some("3260"));
        assert!(iscsi.ether_type.is_none());
        assert_eq!(applications.applications[1].ether_type.as_deref(), Some("0x8906"));
        assert_eq!(applications.applications[2].ether_type.as_deref(), Some("0x88F7"));
        assert!(applications.application_sets.is_empty());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_application_sets() {
        let applications = applications(&juniper::parse_braces(
            r#"
applications {
    application-set web {
        application junos-http;
        application junos-https;
    }
}
"#,
        ))
        .unwrap();
        assert!(applications.applications.is_empty());
        assert_eq!(applications.application_sets[0].name, "web");
        assert_eq!(
            applications.application_sets[0].applications,
            ["junos-http", "junos-https"]
        );
    }

    #[test]
    fn applications_are_optional() {
        assert!(applications(&juniper::parse_braces("system {\n    host-name r1;\n}\n")).is_none());
    }
}
