//! `loss-priority-maps` and `loss-priority-rewrites`
//! `class-of-service { loss-priority-maps { frame-relay-de <name> { loss-priority <level> { ... } } } }`.
//!
//! # See also
//!
//! - [loss-priority-maps](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/loss-priority-maps-edit-cos.html)
//! - [loss-priority-rewrites](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/loss-priority-rewrites-edit-cos.html)

use super::{code_points, typed_children, ClassifierEntry};
use crate::{arg_of, child_block, named_children};
use asterust::config::ConfigLine;

/// A `<type> <name>` entry of `loss-priority-maps` or `loss-priority-rewrites`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LossPriorityMap {
    /// `frame-relay-de`.
    pub kind: String,
    pub name: String,
    pub entries: Vec<ClassifierEntry>,
}

pub(super) fn parse_loss_priority_maps(cos: &ConfigLine, keyword: &str) -> Vec<LossPriorityMap> {
    let Some(block) = child_block(cos, keyword) else {
        return Vec::new();
    };
    typed_children(block)
        .map(|(kind, name, map)| LossPriorityMap {
            kind: kind.to_string(),
            name: name.to_string(),
            entries: named_children(map, "loss-priority")
                .map(|(level, line)| ClassifierEntry {
                    loss_priority: level.to_string(),
                    code_points: arg_of(line, "code-points").map(code_points).unwrap_or_default(),
                })
                .collect(),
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
    loss-priority-maps {
        frame-relay-de fr-in {
            loss-priority low {
                code-points 0;
            }
            loss-priority high {
                code-points [ 1 de ];
            }
        }
    }
    loss-priority-rewrites {
        frame-relay-de fr-out {
            loss-priority high {
                code-points 1;
            }
        }
    }
}
"#;

    #[test]
    fn reads_the_loss_priority_maps() {
        let maps = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .loss_priority_maps;
        assert_eq!(maps.len(), 1);
        assert_eq!(maps[0].kind, "frame-relay-de");
        assert_eq!(maps[0].name, "fr-in");
        assert_eq!(maps[0].entries[0].loss_priority, "low");
        assert_eq!(maps[0].entries[0].code_points, ["0"]);
        assert_eq!(maps[0].entries[1].code_points, ["1", "de"]);
    }

    #[test]
    fn reads_the_loss_priority_rewrites() {
        let rewrites = class_of_service(&juniper::parse_braces(EXTRA))
            .unwrap()
            .loss_priority_rewrites;
        assert_eq!(rewrites.len(), 1);
        assert_eq!(rewrites[0].name, "fr-out");
        assert_eq!(rewrites[0].entries[0].loss_priority, "high");
        assert_eq!(rewrites[0].entries[0].code_points, ["1"]);
    }
}
