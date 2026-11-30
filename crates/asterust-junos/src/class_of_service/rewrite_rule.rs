//! `rewrite-rules`
//! `class-of-service { rewrite-rules { <type> <name> { ... } } }`.
//!
//! # See also
//!
//! - [rewrite-rules](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rewrite-rules-edit-cos.html)
//! - [Example: Configure and Apply Rewrite Rules on a Security Device](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cos-security-devices/topics/example/cos-rewrite-rule-configuring-applying-security.html)

use super::{code_points, typed_children};
use crate::{arg_of, args_of, child_block, named_children};
use asterust::config::ConfigLine;

/// A `loss-priority <level> code-point <value>` statement of a rewrite rule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RewriteEntry {
    pub loss_priority: String,
    /// A bit pattern or a code-point alias.
    pub code_point: Option<String>,
}

/// A `forwarding-class <name>` entry of a rewrite rule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RewriteClass {
    pub name: String,
    pub entries: Vec<RewriteEntry>,
}

/// A `<type> <name>` rewrite rule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RewriteRule {
    /// `dscp`, `dscp-ipv6`, `exp`, `ieee-802.1`, `ieee-802.1ad`, `inet-precedence`, `inet6-precedence` or
    /// `frame-relay-de`.
    pub kind: String,
    pub name: String,
    /// The rewrite rule imported, or `default`.
    pub import: Option<String>,
    pub forwarding_classes: Vec<RewriteClass>,
}

fn parse_entry(arg: &str) -> RewriteEntry {
    let (level, point) = arg.split_once("code-point").unwrap_or((arg, ""));
    RewriteEntry {
        loss_priority: level.trim().to_string(),
        code_point: code_points(point).into_iter().next(),
    }
}

pub(super) fn parse_rewrite_rules(cos: &ConfigLine) -> Vec<RewriteRule> {
    let Some(block) = child_block(cos, "rewrite-rules") else {
        return Vec::new();
    };
    typed_children(block)
        .map(|(kind, name, rule)| RewriteRule {
            kind: kind.to_string(),
            name: name.to_string(),
            import: arg_of(rule, "import").map(str::to_string),
            forwarding_classes: named_children(rule, "forwarding-class")
                .map(|(class, line)| RewriteClass {
                    name: class.to_string(),
                    entries: args_of(line, "loss-priority").into_iter().map(parse_entry).collect(),
                })
                .collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::class_of_service::class_of_service;
    use asterust::config::juniper;

    // The `rewrite-rules` of Example: Configure and Apply Rewrite Rules on a Security Device (Class of Service User
    // Guide for Security Devices), reindented and shortened; see the README "Sources".
    const DOC_REWRITE: &str = r#"
class-of-service {
    rewrite-rules {
        dscp rewrite-dscps {
            forwarding-class be-class {
                loss-priority low code-point 000000;
                loss-priority high code-point 000001;
            }
            forwarding-class ef-class {
                loss-priority low code-point 101110;
                loss-priority high code-point 101111;
            }
            forwarding-class nc-class {
                loss-priority low code-point 110000;
                loss-priority high code-point 110001;
            }
        }
    }
}
"#;

    // Not from documentation: written from the CLI Reference. See the README "Sources".
    const EXTRA: &str = r#"
class-of-service {
    rewrite-rules {
        exp mpls-out {
            import default;
            forwarding-class expedited-forwarding {
                loss-priority low code-point ef;
            }
        }
        frame-relay-de fr-de;
    }
}
"#;

    fn rules(text: &str) -> Vec<super::RewriteRule> {
        class_of_service(&juniper::parse_braces(text)).unwrap().rewrite_rules
    }

    #[test]
    fn reads_the_guide_rewrite_rule() {
        let rules = rules(DOC_REWRITE);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.kind, "dscp");
        assert_eq!(rule.name, "rewrite-dscps");
        assert_eq!(rule.import, None);
        assert_eq!(rule.forwarding_classes.len(), 3);
        let ef = &rule.forwarding_classes[1];
        assert_eq!(ef.name, "ef-class");
        assert_eq!(ef.entries.len(), 2);
        assert_eq!(ef.entries[0].loss_priority, "low");
        assert_eq!(ef.entries[0].code_point.as_deref(), Some("101110"));
        assert_eq!(ef.entries[1].code_point.as_deref(), Some("101111"));
    }

    #[test]
    fn reads_an_alias_an_import_and_a_rule_without_entries() {
        let rules = rules(EXTRA);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].kind, "exp");
        assert_eq!(rules[0].import.as_deref(), Some("default"));
        assert_eq!(
            rules[0].forwarding_classes[0].entries[0].code_point.as_deref(),
            Some("ef")
        );
        assert_eq!(rules[1].kind, "frame-relay-de");
        assert_eq!(rules[1].name, "fr-de");
        assert!(rules[1].forwarding_classes.is_empty());
    }
}
