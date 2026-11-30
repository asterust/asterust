//! `forwarding-classes`
//! `class-of-service { forwarding-classes { ... } }`.
//!
//! Both the one-to-one `queue <number> <name>` form and the `class <name> queue-num <number>` form are read. The
//! `restricted-queues` statement is not extracted.
//!
//! # See also
//!
//! - [forwarding-classes](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/forwarding-classes-edit-class-of-service.html)
//! - [class (forwarding classes)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/class-edit-class-of-service.html)
//! - [queue (forwarding classes)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/queue-edit-cos-forwarding-classes.html)
//! - [priority (forwarding classes)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/priority-edit-cos-forwarding-classes.html)
//! - [Example: Configuring Forwarding Classes](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cos-security-devices/topics/example/cos-forwarding-class-configuring-security.html)
//! - [Example: Assigning Forwarding Classes to Output Queues](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cos-security-devices/topics/example/cos-forwarding-class-output-queue-assigning-security.html)

use super::words;
use crate::{active_children, child_block, value_after};
use asterust::config::ConfigLine;

/// A forwarding class and the output queue it maps to.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ForwardingClass {
    pub name: String,
    /// The output queue number.
    pub queue: Option<String>,
    /// The fabric priority, `high` or `low`.
    pub priority: Option<String>,
    pub no_loss: bool,
    pub latency_ecn: bool,
    pub pfc_priority: Option<String>,
    pub restricted_queue: bool,
}

fn class(name: &str, queue: Option<String>, options: &[&str]) -> ForwardingClass {
    ForwardingClass {
        name: name.to_string(),
        queue,
        priority: value_after(options, "priority"),
        no_loss: options.contains(&"no-loss"),
        latency_ecn: options.contains(&"latency-ecn"),
        pfc_priority: value_after(options, "pfc-priority"),
        restricted_queue: options.contains(&"restricted-queue"),
    }
}

/// `queue <number> <name> [priority ...]`.
fn from_queue(line: &ConfigLine) -> Option<ForwardingClass> {
    let words = words(line, 1);
    let (queue, name) = (words.first()?, words.get(1)?);
    Some(class(name, Some(queue.to_string()), &words[2..]))
}

/// `class <name> [queue-num <number> ...]`.
fn from_class(line: &ConfigLine, skip: usize) -> Option<ForwardingClass> {
    let words = words(line, skip);
    let name = words.first()?;
    let options = &words[1..];
    Some(class(name, value_after(options, "queue-num"), options))
}

pub(super) fn parse_forwarding_classes(cos: &ConfigLine) -> Vec<ForwardingClass> {
    let Some(block) = child_block(cos, "forwarding-classes") else {
        return Vec::new();
    };
    let mut classes = Vec::new();
    for child in active_children(block) {
        if child.arg("queue").is_some() {
            classes.extend(from_queue(child));
        } else if child.arg("class").is_some() {
            classes.extend(from_class(child, 1));
        } else if child.text == "class" {
            classes.extend(active_children(child).filter_map(|entry| from_class(entry, 0)));
        }
    }
    classes
}

#[cfg(test)]
mod tests {
    use crate::class_of_service::class_of_service;
    use asterust::config::juniper;

    // The `forwarding-classes` of Example: Configuring Forwarding Classes and Example: Assigning Forwarding Classes to
    // Output Queues (Class of Service User Guide for Security Devices), wrapped in `class-of-service`; see the README
    // "Sources".
    const DOC_QUEUES: &str = r#"
class-of-service {
    forwarding-classes {
        queue 0 be;
        queue 1 ef;
        queue 2 af;
        queue 3 nc;
        queue 4 ef1;
        queue 5 ef2;
        queue 6 af1;
        queue 7 nc1;
    }
}
"#;

    // Not from documentation: written from the CLI Reference. See the README "Sources".
    const EXTRA: &str = r#"
class-of-service {
    forwarding-classes {
        queue 0 best-effort priority low;
        queue 3 network-control {
            priority high;
        }
        class voice queue-num 5 priority high;
        class storage {
            queue-num 4 no-loss;
            pfc-priority 3;
        }
        class video queue-num 6 latency-ecn;
        class {
            nested {
                queue-num 7;
                restricted-queue;
            }
        }
    }
}
"#;

    fn classes(text: &str) -> Vec<super::ForwardingClass> {
        class_of_service(&juniper::parse_braces(text))
            .unwrap()
            .forwarding_classes
    }

    #[test]
    fn reads_the_guide_queues() {
        let classes = classes(DOC_QUEUES);
        assert_eq!(classes.len(), 8);
        assert_eq!(classes[0].name, "be");
        assert_eq!(classes[0].queue.as_deref(), Some("0"));
        assert_eq!(classes[7].name, "nc1");
        assert_eq!(classes[7].queue.as_deref(), Some("7"));
        assert_eq!(classes[3].priority, None);
        assert!(!classes[3].no_loss);
    }

    #[test]
    fn reads_the_queue_form_with_a_priority() {
        let classes = classes(EXTRA);
        assert_eq!(classes[0].name, "best-effort");
        assert_eq!(classes[0].priority.as_deref(), Some("low"));
        assert_eq!(classes[1].name, "network-control");
        assert_eq!(classes[1].queue.as_deref(), Some("3"));
        assert_eq!(classes[1].priority.as_deref(), Some("high"));
    }

    #[test]
    fn reads_the_class_form() {
        let classes = classes(EXTRA);
        assert_eq!(classes.len(), 6);
        assert_eq!(classes[2].name, "voice");
        assert_eq!(classes[2].queue.as_deref(), Some("5"));
        assert_eq!(classes[2].priority.as_deref(), Some("high"));
        assert_eq!(classes[3].name, "storage");
        assert_eq!(classes[3].queue.as_deref(), Some("4"));
        assert!(classes[3].no_loss);
        assert_eq!(classes[3].pfc_priority.as_deref(), Some("3"));
        assert!(classes[4].latency_ecn);
        assert_eq!(classes[5].name, "nested");
        assert_eq!(classes[5].queue.as_deref(), Some("7"));
        assert!(classes[5].restricted_queue);
    }
}
