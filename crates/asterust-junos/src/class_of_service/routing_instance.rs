//! `routing-instances` and `system-defaults`
//! `class-of-service { routing-instances <name> { ... } system-defaults { ... } }`.
//!
//! # See also
//!
//! - [routing-instances (class-of-service)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/routing-instances-edit-cos.html)
//! - [system-defaults](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/system-defaults-edit-cos.html)

use super::interface::{parse_mappings, AppliedMapping};
use crate::{active_children, arg_of, child_block, has_leaf, named_children};
use asterust::config::ConfigLine;

/// A `routing-instances <name>` entry of `class-of-service`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CosRoutingInstance {
    pub name: String,
    pub classifiers: Vec<AppliedMapping>,
    /// `no-default` of the classifiers.
    pub no_default: bool,
    pub policy_map: Option<String>,
}

/// The `system-defaults` block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SystemDefaults {
    /// The global default EXP classifier.
    pub exp_classifier: Option<String>,
    pub interface_set_input: Option<String>,
    pub interface_set_output: Option<String>,
}

pub(super) fn parse_routing_instances(cos: &ConfigLine) -> Vec<CosRoutingInstance> {
    named_children(cos, "routing-instances")
        .map(|(name, instance)| CosRoutingInstance {
            name: name.to_string(),
            classifiers: parse_mappings(instance, "classifiers"),
            no_default: child_block(instance, "classifiers").is_some_and(|block| has_leaf(block, "no-default")),
            policy_map: arg_of(instance, "policy-map").map(str::to_string),
        })
        .collect()
}

pub(super) fn parse_system_defaults(cos: &ConfigLine) -> Option<SystemDefaults> {
    let defaults = child_block(cos, "system-defaults")?;
    let profiles = child_block(defaults, "traffic-control-profiles");
    Some(SystemDefaults {
        exp_classifier: active_children(defaults)
            .find(|child| child.arg("classifiers") == Some("exp"))
            .and_then(|child| active_children(child).next())
            .and_then(|classifier| classifier.text.split_whitespace().next())
            .map(str::to_string),
        interface_set_input: profiles.and_then(|block| arg_of(block, "interface-set-input").map(str::to_string)),
        interface_set_output: profiles.and_then(|block| arg_of(block, "interface-set-output").map(str::to_string)),
    })
}

#[cfg(test)]
mod tests {
    use crate::class_of_service::class_of_service;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference. See the README "Sources".
    const EXTRA: &str = r#"
class-of-service {
    routing-instances CUSTOMER-A {
        classifiers {
            dscp customer-dscp;
            exp customer-exp;
            no-default;
        }
        policy-map customer-map;
    }
    routing-instances CUSTOMER-B {
        classifiers {
            ieee-802.1 default;
        }
    }
    system-defaults {
        classifiers exp {
            mpls-default;
        }
        traffic-control-profiles {
            interface-set-input tcp-in;
            interface-set-output tcp-out;
        }
    }
}
"#;

    #[test]
    fn reads_the_routing_instances() {
        let instances = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .routing_instances;
        assert_eq!(instances.len(), 2);
        assert_eq!(instances[0].name, "CUSTOMER-A");
        assert_eq!(instances[0].classifiers.len(), 2);
        assert_eq!(instances[0].classifiers[1].kind, "exp");
        assert_eq!(instances[0].classifiers[1].name, "customer-exp");
        assert!(instances[0].no_default);
        assert_eq!(instances[0].policy_map.as_deref(), Some("customer-map"));
        assert_eq!(instances[1].classifiers[0].name, "default");
        assert!(!instances[1].no_default);
        assert_eq!(instances[1].policy_map, None);
    }

    #[test]
    fn reads_the_system_defaults() {
        let defaults = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .system_defaults
            .unwrap();
        assert_eq!(defaults.exp_classifier.as_deref(), Some("mpls-default"));
        assert_eq!(defaults.interface_set_input.as_deref(), Some("tcp-in"));
        assert_eq!(defaults.interface_set_output.as_deref(), Some("tcp-out"));
    }

    #[test]
    fn a_bare_system_defaults_has_nothing_set() {
        let cos = class_of_service(&juniper::parse_braces("class-of-service {\n    system-defaults;\n}\n")).unwrap();
        assert_eq!(cos.system_defaults, Some(Default::default()));
    }
}
