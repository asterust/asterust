//! `application`
//! `applications { application <name> { ... } }`.
//!
//! # See also
//!
//! - [application (Applications)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/application-edit-applications-srx.html)
//! - [application](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/application-edit-applications.html)
//! - [applications (QFX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/applications-edit-qfx-series.html)

use crate::{arg_of, has_leaf, named_children};
use asterust::config::ConfigLine;

/// A `term <name>` of an application.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApplicationTerm {
    pub name: String,
    /// `alg`: the application layer gateway.
    pub alg: Option<String>,
    pub destination_port: Option<String>,
    pub source_port: Option<String>,
    pub protocol: Option<String>,
    pub icmp_code: Option<String>,
    pub icmp_type: Option<String>,
    pub icmp6_code: Option<String>,
    pub icmp6_type: Option<String>,
    /// `inactivity-timeout`: seconds, or `never`.
    pub inactivity_timeout: Option<String>,
    pub rpc_program_number: Option<String>,
    pub uuid: Option<String>,
}

/// An `application <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Application {
    pub name: String,
    pub description: Option<String>,
    pub application_protocol: Option<String>,
    /// `protocol`: a name such as `tcp` and `udp`, or a number.
    pub protocol: Option<String>,
    pub destination_port: Option<String>,
    pub source_port: Option<String>,
    /// `ether-type`: a Layer 2 application, e.g. `0x8906` for FCoE.
    pub ether_type: Option<String>,
    pub icmp_code: Option<String>,
    pub icmp_type: Option<String>,
    pub icmp6_code: Option<String>,
    pub icmp6_type: Option<String>,
    /// `inactivity-timeout`: seconds, or `never`.
    pub inactivity_timeout: Option<String>,
    pub child_inactivity_timeout: Option<String>,
    pub gate_timeout: Option<String>,
    pub rpc_program_number: Option<String>,
    pub snmp_command: Option<String>,
    pub ttl_threshold: Option<String>,
    pub uuid: Option<String>,
    pub do_not_translate_a_query_to_aaaa_query: bool,
    pub do_not_translate_aaaa_query_to_a_query: bool,
    pub terms: Vec<ApplicationTerm>,
}

fn text(line: &ConfigLine, keyword: &str) -> Option<String> {
    arg_of(line, keyword).map(str::to_string)
}

fn parse_term(name: &str, term: &ConfigLine) -> ApplicationTerm {
    ApplicationTerm {
        name: name.to_string(),
        alg: text(term, "alg"),
        destination_port: text(term, "destination-port"),
        source_port: text(term, "source-port"),
        protocol: text(term, "protocol"),
        icmp_code: text(term, "icmp-code"),
        icmp_type: text(term, "icmp-type"),
        icmp6_code: text(term, "icmp6-code"),
        icmp6_type: text(term, "icmp6-type"),
        inactivity_timeout: text(term, "inactivity-timeout"),
        rpc_program_number: text(term, "rpc-program-number"),
        uuid: text(term, "uuid"),
    }
}

pub(super) fn parse_application(name: &str, line: &ConfigLine) -> Application {
    Application {
        name: name.to_string(),
        description: text(line, "description"),
        application_protocol: text(line, "application-protocol"),
        protocol: text(line, "protocol"),
        destination_port: text(line, "destination-port"),
        source_port: text(line, "source-port"),
        ether_type: text(line, "ether-type"),
        icmp_code: text(line, "icmp-code"),
        icmp_type: text(line, "icmp-type"),
        icmp6_code: text(line, "icmp6-code"),
        icmp6_type: text(line, "icmp6-type"),
        inactivity_timeout: text(line, "inactivity-timeout"),
        child_inactivity_timeout: text(line, "child-inactivity-timeout"),
        gate_timeout: text(line, "gate-timeout"),
        rpc_program_number: text(line, "rpc-program-number"),
        snmp_command: text(line, "snmp-command"),
        ttl_threshold: text(line, "ttl-threshold"),
        uuid: text(line, "uuid"),
        do_not_translate_a_query_to_aaaa_query: has_leaf(line, "do-not-translate-A-query-to-AAAA-query"),
        do_not_translate_aaaa_query_to_a_query: has_leaf(line, "do-not-translate-AAAA-query-to-A-query"),
        terms: named_children(line, "term")
            .map(|(name, term)| parse_term(name, term))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::applications::applications;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_every_application_statement() {
        let applications = applications(&juniper::parse_braces(
            r#"
applications {
    application custom {
        application-protocol http;
        child-inactivity-timeout 30;
        description "custom web";
        destination-port 8080;
        gate-timeout 60;
        icmp-code 1;
        icmp-type 3;
        icmp6-code 2;
        icmp6-type 4;
        inactivity-timeout never;
        protocol 6;
        rpc-program-number 100;
        snmp-command get;
        source-port 1024-65535;
        ttl-threshold 2;
        uuid 12345678-1234-1234-1234-123456789abc;
        do-not-translate-A-query-to-AAAA-query;
        do-not-translate-AAAA-query-to-A-query;
    }
}
"#,
        ))
        .unwrap();
        let app = &applications.applications[0];
        assert_eq!(app.application_protocol.as_deref(), Some("http"));
        assert_eq!(app.child_inactivity_timeout.as_deref(), Some("30"));
        assert_eq!(app.description.as_deref(), Some("custom web"));
        assert_eq!(app.destination_port.as_deref(), Some("8080"));
        assert_eq!(app.gate_timeout.as_deref(), Some("60"));
        assert_eq!(
            (app.icmp_code.as_deref(), app.icmp_type.as_deref()),
            (Some("1"), Some("3"))
        );
        assert_eq!(
            (app.icmp6_code.as_deref(), app.icmp6_type.as_deref()),
            (Some("2"), Some("4"))
        );
        assert_eq!(app.inactivity_timeout.as_deref(), Some("never"));
        assert_eq!(app.protocol.as_deref(), Some("6"));
        assert_eq!(app.rpc_program_number.as_deref(), Some("100"));
        assert_eq!(app.snmp_command.as_deref(), Some("get"));
        assert_eq!(app.source_port.as_deref(), Some("1024-65535"));
        assert_eq!(app.ttl_threshold.as_deref(), Some("2"));
        assert_eq!(app.uuid.as_deref(), Some("12345678-1234-1234-1234-123456789abc"));
        assert!(app.do_not_translate_a_query_to_aaaa_query && app.do_not_translate_aaaa_query_to_a_query);
        assert!(app.terms.is_empty());
    }

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn reads_terms() {
        let applications = applications(&juniper::parse_braces(
            r#"
applications {
    application multi {
        term t1 {
            alg ftp;
            destination-port 21;
            protocol tcp;
            inactivity-timeout 600;
        }
        term t2 {
            icmp-type 8;
            icmp-code 0;
            icmp6-type 128;
            icmp6-code 0;
            rpc-program-number 7;
            source-port 53;
            uuid abc;
            protocol icmp;
        }
    }
}
"#,
        ))
        .unwrap();
        let terms = &applications.applications[0].terms;
        assert_eq!(terms.len(), 2);
        assert_eq!(terms[0].name, "t1");
        assert_eq!(terms[0].alg.as_deref(), Some("ftp"));
        assert_eq!(terms[0].destination_port.as_deref(), Some("21"));
        assert_eq!(terms[0].protocol.as_deref(), Some("tcp"));
        assert_eq!(terms[0].inactivity_timeout.as_deref(), Some("600"));
        assert_eq!(
            (terms[1].icmp_type.as_deref(), terms[1].icmp_code.as_deref()),
            (Some("8"), Some("0"))
        );
        assert_eq!(
            (terms[1].icmp6_type.as_deref(), terms[1].icmp6_code.as_deref()),
            (Some("128"), Some("0"))
        );
        assert_eq!(terms[1].rpc_program_number.as_deref(), Some("7"));
        assert_eq!(terms[1].source_port.as_deref(), Some("53"));
        assert_eq!(terms[1].uuid.as_deref(), Some("abc"));
    }
}
