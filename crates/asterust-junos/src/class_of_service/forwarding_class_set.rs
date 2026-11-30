//! `forwarding-class-sets` and `restricted-queues`
//! `class-of-service { forwarding-class-sets { <name> { class <class>; } } restricted-queues { ... } }`.
//!
//! # See also
//!
//! - [forwarding-class-sets](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/forwarding-class-sets-edit-class-of-service.html)
//! - [restricted-queues](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/restricted-queues-edit-cos.html)

use crate::{active_children, args_of, child_block, split_name, value_after};
use asterust::config::ConfigLine;

/// A `forwarding-class-sets` entry (a priority group) and the forwarding classes it contains.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ForwardingClassSet {
    pub name: String,
    pub classes: Vec<String>,
}

/// A `forwarding-class <name> queue <number>` entry of `restricted-queues`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RestrictedQueue {
    pub forwarding_class: String,
    pub queue: Option<String>,
}

pub(super) fn parse_forwarding_class_sets(cos: &ConfigLine) -> Vec<ForwardingClassSet> {
    let Some(block) = child_block(cos, "forwarding-class-sets") else {
        return Vec::new();
    };
    active_children(block)
        .filter_map(|set| {
            Some(ForwardingClassSet {
                name: set.text.split_whitespace().next()?.to_string(),
                classes: args_of(set, "class").into_iter().map(str::to_string).collect(),
            })
        })
        .collect()
}

pub(super) fn parse_restricted_queues(cos: &ConfigLine) -> Vec<RestrictedQueue> {
    let Some(block) = child_block(cos, "restricted-queues") else {
        return Vec::new();
    };
    args_of(block, "forwarding-class")
        .into_iter()
        .map(|arg| {
            let (class, rest) = split_name(arg);
            let words: Vec<&str> = rest.split_whitespace().collect();
            RestrictedQueue {
                forwarding_class: class.to_string(),
                queue: value_after(&words, "queue"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::class_of_service::class_of_service;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference. See the README "Sources".
    const EXTRA: &str = r#"
class-of-service {
    forwarding-class-sets {
        VOICE-GROUP {
            class expedited-forwarding;
            class network-control;
        }
        empty;
    }
    restricted-queues {
        forwarding-class best-effort queue 4;
        forwarding-class expedited-forwarding queue 5;
    }
}
"#;

    #[test]
    fn reads_the_forwarding_class_sets() {
        let sets = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .forwarding_class_sets;
        assert_eq!(sets.len(), 2);
        assert_eq!(sets[0].name, "VOICE-GROUP");
        assert_eq!(sets[0].classes, ["expedited-forwarding", "network-control"]);
        assert_eq!(sets[1].name, "empty");
        assert!(sets[1].classes.is_empty());
    }

    #[test]
    fn reads_the_restricted_queues() {
        let queues = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .restricted_queues;
        assert_eq!(queues.len(), 2);
        assert_eq!(queues[0].forwarding_class, "best-effort");
        assert_eq!(queues[0].queue.as_deref(), Some("4"));
        assert_eq!(queues[1].forwarding_class, "expedited-forwarding");
        assert_eq!(queues[1].queue.as_deref(), Some("5"));
    }
}
