//! `extensions`
//! `system { extensions { ... } }`.
//!
//! # See also
//!
//! - [extensions](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/extensions-edit-system.html)
//! - [source (JET Scripts)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/source-edit-system-extensions.html)
//! - [routing-instance (JET Scripts)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/routing-instance-edit-system-extensions.html)
//! - [traceoptions (Extensions)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/traceoptions-edit-system-extensions-jet.html)
//! - [start (Scripts)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/start-edit-system-scripts.html)
//! - [checksum (Scripts)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/checksum-edit-system-scripts.html)
//! - [cert-file (Scripts)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/cert-file-edit-system-scripts.html)
//!
//! `refresh` and `refresh-from` are not read: setting them runs an operation and does not add a
//! statement to the configuration.

use super::scripts::{checksum, start_mem_factor};
use crate::protocols::traceoptions::{parse_traceoptions, Traceoptions};
use crate::{active_children, arg_of, args_of, child_block, has_leaf, list_values, named_children, split_name};
use asterust::config::ConfigLine;

/// A `file <name>` of `extension-service application`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExtensionApplication {
    pub name: String,
    pub arguments: Option<String>,
    pub daemonize: bool,
    /// `bash`, `python` or `python3`.
    pub interpreter: Option<String>,
    pub optional: bool,
    pub routing_instance: Option<String>,
    pub username: Option<String>,
    pub respawn_on_normal_exit: bool,
    /// The URL the file is refreshed from.
    pub source: Option<String>,
    /// `md5`, `sha-256` or `sha1`, from `checksum`.
    pub checksum_algorithm: Option<String>,
    pub checksum: Option<String>,
    /// The certificate used to validate the server when refreshing from HTTPS.
    pub cert_file: Option<String>,
    /// Percentage, from `start { start-options { mem-factor } }`.
    pub start_mem_factor: Option<String>,
    pub traceoptions: Option<Traceoptions>,
}

/// A `license-type <license> deployment-scope [ ... ]` line of a provider.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ProviderLicense {
    pub license_type: String,
    pub deployment_scopes: Vec<String>,
}

/// A provider under `extensions providers`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExtensionProvider {
    pub id: String,
    pub licenses: Vec<ProviderLicense>,
}

/// The `system extensions` configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Extensions {
    /// Files from `extension-service { application { file ... } }`.
    pub applications: Vec<ExtensionApplication>,
    pub max_datasize: Option<String>,
    /// Percentage, from the application-level `start { start-options { mem-factor } }`.
    pub start_mem_factor: Option<String>,
    /// The application-level `traceoptions`.
    pub traceoptions: Option<Traceoptions>,
    pub providers: Vec<ExtensionProvider>,
}

pub(super) fn parse_extensions(extensions: &ConfigLine) -> Extensions {
    let application =
        child_block(extensions, "extension-service").and_then(|service| child_block(service, "application"));
    Extensions {
        applications: application
            .map(|application| {
                named_children(application, "file")
                    .map(|(name, file)| {
                        let (checksum_algorithm, checksum) = checksum(file);
                        ExtensionApplication {
                            name: name.to_string(),
                            arguments: arg_of(file, "arguments").map(str::to_string),
                            daemonize: has_leaf(file, "daemonize"),
                            interpreter: arg_of(file, "interpreter").map(str::to_string),
                            optional: has_leaf(file, "optional"),
                            routing_instance: arg_of(file, "routing-instance").map(str::to_string),
                            username: arg_of(file, "username").map(str::to_string),
                            respawn_on_normal_exit: has_leaf(file, "respawn-on-normal-exit"),
                            source: arg_of(file, "source").map(str::to_string),
                            checksum_algorithm,
                            checksum,
                            cert_file: arg_of(file, "cert-file").map(str::to_string),
                            start_mem_factor: start_mem_factor(file),
                            traceoptions: parse_traceoptions(file),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default(),
        max_datasize: application
            .and_then(|application| arg_of(application, "max-datasize"))
            .map(str::to_string),
        start_mem_factor: application.and_then(start_mem_factor),
        traceoptions: application.and_then(parse_traceoptions),
        providers: child_block(extensions, "providers")
            .map(|providers| {
                active_children(providers)
                    .map(|provider| ExtensionProvider {
                        id: provider.text.clone(),
                        licenses: args_of(provider, "license-type")
                            .into_iter()
                            .map(|arg| {
                                let (license_type, rest) = split_name(arg);
                                ProviderLicense {
                                    license_type: license_type.to_string(),
                                    deployment_scopes: rest
                                        .strip_prefix("deployment-scope")
                                        .map(list_values)
                                        .unwrap_or_default(),
                                }
                            })
                            .collect(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use crate::system::system;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax page. See the README "Sources".
    const EXTENSIONS: &str = r#"
system {
    extensions {
        extension-service {
            application {
                file monitor.py {
                    arguments "--verbose";
                    daemonize;
                    interpreter python3;
                    optional;
                    routing-instance mgmt_junos;
                    username jet;
                    checksum sha-256 abc123;
                }
                file plain.sh;
                max-datasize 64m;
            }
        }
        providers {
            ISV1 {
                license-type juniper deployment-scope [ commercial ];
                license-type customer deployment-scope [ poc commercial ];
            }
        }
    }
}
"#;

    #[test]
    fn extracts_extension_applications() {
        let extensions = system(&juniper::parse_braces(EXTENSIONS)).unwrap().extensions.unwrap();
        assert_eq!(extensions.max_datasize.as_deref(), Some("64m"));
        let names: Vec<_> = extensions.applications.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["monitor.py", "plain.sh"]);

        let monitor = &extensions.applications[0];
        assert_eq!(monitor.arguments.as_deref(), Some("--verbose"));
        assert!(monitor.daemonize);
        assert!(monitor.optional);
        assert_eq!(monitor.interpreter.as_deref(), Some("python3"));
        assert_eq!(monitor.routing_instance.as_deref(), Some("mgmt_junos"));
        assert_eq!(monitor.username.as_deref(), Some("jet"));

        let plain = &extensions.applications[1];
        assert!(!plain.daemonize);
        assert_eq!(plain.interpreter, None);
    }

    #[test]
    fn extracts_extension_providers() {
        let extensions = system(&juniper::parse_braces(EXTENSIONS)).unwrap().extensions.unwrap();
        assert_eq!(extensions.providers.len(), 1);
        let provider = &extensions.providers[0];
        assert_eq!(provider.id, "ISV1");
        assert_eq!(provider.licenses.len(), 2);
        assert_eq!(provider.licenses[0].license_type, "juniper");
        assert_eq!(provider.licenses[0].deployment_scopes, ["commercial"]);
        assert_eq!(provider.licenses[1].deployment_scopes, ["poc", "commercial"]);
    }

    #[test]
    fn extracts_application_sources_and_tracing() {
        let extensions = system(&juniper::parse_braces(
            r#"
system {
    extensions {
        extension-service {
            application {
                start {
                    start-options {
                        mem-factor 40;
                    }
                }
                traceoptions {
                    file jet.log;
                    flag all;
                }
                file monitor.py {
                    respawn-on-normal-exit;
                    source https://jet.example.net/monitor.py;
                    checksum sha-256 abc123;
                    cert-file /var/db/certs/ca.pem;
                    start {
                        start-options {
                            mem-factor 60;
                        }
                    }
                    traceoptions {
                        file monitor.log;
                        flag init;
                    }
                }
            }
        }
    }
}
"#,
        ))
        .unwrap()
        .extensions
        .unwrap();
        assert_eq!(extensions.start_mem_factor.as_deref(), Some("40"));
        assert_eq!(extensions.traceoptions.unwrap().file.as_deref(), Some("jet.log"));
        let monitor = &extensions.applications[0];
        assert!(monitor.respawn_on_normal_exit);
        assert_eq!(monitor.source.as_deref(), Some("https://jet.example.net/monitor.py"));
        assert_eq!(monitor.checksum_algorithm.as_deref(), Some("sha-256"));
        assert_eq!(monitor.checksum.as_deref(), Some("abc123"));
        assert_eq!(monitor.cert_file.as_deref(), Some("/var/db/certs/ca.pem"));
        assert_eq!(monitor.start_mem_factor.as_deref(), Some("60"));
        assert_eq!(
            monitor.traceoptions.as_ref().unwrap().file.as_deref(),
            Some("monitor.log")
        );
    }

    #[test]
    fn extensions_with_only_providers() {
        let extensions = system(&juniper::parse_braces(
            "system {\n    extensions {\n        providers {\n            ISV2;\n        }\n    }\n}\n",
        ))
        .unwrap()
        .extensions
        .unwrap();
        assert!(extensions.applications.is_empty());
        assert_eq!(extensions.max_datasize, None);
        assert_eq!(extensions.providers[0].id, "ISV2");
        assert!(extensions.providers[0].licenses.is_empty());
    }

    #[test]
    fn no_extensions_is_none() {
        let system = system(&juniper::parse_braces("system {\n    host-name pe1;\n}\n")).unwrap();
        assert!(system.extensions.is_none());
    }
}
