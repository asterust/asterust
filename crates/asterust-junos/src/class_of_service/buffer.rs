//! `shared-buffer` and `dynamic-threshold-profile`
//! `class-of-service { shared-buffer { ingress { ... } egress { ... } } dynamic-threshold-profile <name> { ... } }`.
//!
//! # See also
//!
//! - [shared-buffer](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/shared-buffer-edit-class-of-service-qfx-series.html)
//! - [buffer-partition](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/buffer-partition-edit-class-of-service-egress-qfx-series.html)
//! - [dynamic-threshold-profile](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/dynamic-threshold-profile-edit-class-of-service.html)

use super::words;
use crate::{active_children, arg_of, child_block, named_children, value_after};
use asterust::config::ConfigLine;

/// A `buffer-partition <kind>` entry of a shared buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct BufferPartition {
    /// `lossless`, `lossless-headroom`, `lossy` or `multicast`.
    pub kind: String,
    pub percent: Option<String>,
    pub dynamic_threshold: Option<String>,
}

/// The `ingress` or `egress` block of `shared-buffer`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SharedBufferDirection {
    pub percent: Option<String>,
    pub partitions: Vec<BufferPartition>,
}

/// The `shared-buffer` block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SharedBuffer {
    pub ingress: Option<SharedBufferDirection>,
    pub egress: Option<SharedBufferDirection>,
}

/// A `priority-group` or `priority-group-all` entry of a dynamic threshold profile.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PriorityGroupThreshold {
    /// `None` for `priority-group-all`.
    pub priority_group: Option<String>,
    pub dynamic_threshold: Option<String>,
}

/// A `dynamic-threshold-profile` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DynamicThresholdProfile {
    pub name: String,
    pub ingress: Vec<PriorityGroupThreshold>,
}

fn parse_direction(block: &ConfigLine) -> SharedBufferDirection {
    SharedBufferDirection {
        percent: arg_of(block, "percent").map(str::to_string),
        partitions: named_children(block, "buffer-partition")
            .map(|(kind, partition)| BufferPartition {
                kind: kind.to_string(),
                percent: arg_of(partition, "percent").map(str::to_string),
                dynamic_threshold: arg_of(partition, "dynamic-threshold").map(str::to_string),
            })
            .collect(),
    }
}

pub(super) fn parse_shared_buffer(cos: &ConfigLine) -> Option<SharedBuffer> {
    let buffer = child_block(cos, "shared-buffer")?;
    Some(SharedBuffer {
        ingress: child_block(buffer, "ingress").map(parse_direction),
        egress: child_block(buffer, "egress").map(parse_direction),
    })
}

pub(super) fn parse_dynamic_threshold_profiles(cos: &ConfigLine) -> Vec<DynamicThresholdProfile> {
    named_children(cos, "dynamic-threshold-profile")
        .map(|(name, profile)| DynamicThresholdProfile {
            name: name.to_string(),
            ingress: child_block(profile, "ingress")
                .map(|ingress| {
                    active_children(ingress)
                        .filter_map(|group| {
                            let words = words(group, 0);
                            let (keyword, rest) = (words.first()?, &words[1..]);
                            let priority_group = match *keyword {
                                "priority-group" => Some(rest.first()?.to_string()),
                                "priority-group-all" => None,
                                _ => return None,
                            };
                            Some(PriorityGroupThreshold {
                                priority_group,
                                dynamic_threshold: value_after(rest, "dynamic-threshold"),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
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
    shared-buffer {
        ingress {
            percent 100;
            buffer-partition lossless {
                percent 50;
                dynamic-threshold 7;
            }
            buffer-partition lossless-headroom {
                percent 10;
            }
        }
        egress {
            percent 90;
            buffer-partition multicast {
                percent 20;
            }
        }
    }
    dynamic-threshold-profile DT1 {
        ingress {
            priority-group 3 dynamic-threshold 5;
            priority-group-all dynamic-threshold 7;
        }
    }
    dynamic-threshold-profile DT2;
}
"#;

    #[test]
    fn reads_the_shared_buffer() {
        let buffer = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .shared_buffer
            .unwrap();
        let ingress = buffer.ingress.unwrap();
        assert_eq!(ingress.percent.as_deref(), Some("100"));
        assert_eq!(ingress.partitions.len(), 2);
        assert_eq!(ingress.partitions[0].kind, "lossless");
        assert_eq!(ingress.partitions[0].percent.as_deref(), Some("50"));
        assert_eq!(ingress.partitions[0].dynamic_threshold.as_deref(), Some("7"));
        assert_eq!(ingress.partitions[1].dynamic_threshold, None);
        let egress = buffer.egress.unwrap();
        assert_eq!(egress.percent.as_deref(), Some("90"));
        assert_eq!(egress.partitions[0].kind, "multicast");
    }

    #[test]
    fn reads_the_dynamic_threshold_profiles() {
        let profiles = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .dynamic_threshold_profiles;
        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0].name, "DT1");
        assert_eq!(profiles[0].ingress[0].priority_group.as_deref(), Some("3"));
        assert_eq!(profiles[0].ingress[0].dynamic_threshold.as_deref(), Some("5"));
        assert_eq!(profiles[0].ingress[1].priority_group, None);
        assert_eq!(profiles[0].ingress[1].dynamic_threshold.as_deref(), Some("7"));
        assert!(profiles[1].ingress.is_empty());
    }
}
