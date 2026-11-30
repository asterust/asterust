//! `class-of-service`
//! `class-of-service { ... }`.
//!
//! This reads the definitions (classifiers, code-point aliases, forwarding classes, rewrite rules, schedulers,
//! scheduler maps, drop profiles and traffic-control profiles) and their application to `interfaces` and
//! `interface-set`. The other statements (`routing-instances`, `host-outbound-traffic`, `forwarding-policy`,
//! `virtual-channels`, ...) are not extracted.
//!
//! # See also
//!
//! - [`[edit class-of-service]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-class-of-service.html)

mod classifier;
mod code_point_alias;
mod drop_profile;
mod forwarding_class;
mod interface;
mod rewrite_rule;
mod scheduler;
mod scheduler_map;
mod traffic_control_profile;

pub use classifier::{Classifier, ClassifierClass, ClassifierEntry};
pub use code_point_alias::CodePointAlias;
pub use drop_profile::{DropPoint, DropProfile, DropProfileInterpolation};
pub use forwarding_class::ForwardingClass;
pub use interface::{AppliedMapping, AppliedProfile, CosBinding, CosInterface, CosInterfaceSet, CosSettings, CosUnit};
pub use rewrite_rule::{RewriteClass, RewriteEntry, RewriteRule};
pub use scheduler::{DropProfileMap, Scheduler, SchedulerRate};
pub use scheduler_map::{SchedulerMap, SchedulerMapEntry};
pub use traffic_control_profile::{OverheadAccounting, ProfileRate, TrafficControlProfile};

use crate::{active_children, list_values, split_keyword, top_level, unquote};
use asterust::config::{Config, ConfigLine};
use classifier::parse_classifiers;
use code_point_alias::parse_code_point_aliases;
use drop_profile::parse_drop_profiles;
use forwarding_class::parse_forwarding_classes;
use interface::parse_interfaces;
use rewrite_rule::parse_rewrite_rules;
use scheduler::parse_schedulers;
use scheduler_map::parse_scheduler_maps;
use traffic_control_profile::parse_traffic_control_profiles;

/// The `class-of-service` configuration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ClassOfService {
    pub classifiers: Vec<Classifier>,
    pub code_point_aliases: Vec<CodePointAlias>,
    pub forwarding_classes: Vec<ForwardingClass>,
    pub rewrite_rules: Vec<RewriteRule>,
    pub schedulers: Vec<Scheduler>,
    pub scheduler_maps: Vec<SchedulerMap>,
    pub drop_profiles: Vec<DropProfile>,
    pub traffic_control_profiles: Vec<TrafficControlProfile>,
    pub interfaces: Vec<CosInterface>,
    pub interface_sets: Vec<CosInterfaceSet>,
}

/// Words of `line` after its first `skip` words, then those of its children, without list brackets.
fn words(line: &ConfigLine, skip: usize) -> Vec<&str> {
    line.text
        .split_whitespace()
        .skip(skip)
        .chain(active_children(line).flat_map(|child| child.text.split_whitespace()))
        .filter(|word| *word != "[" && *word != "]")
        .collect()
}

/// The `<type> <name>` children of `block`, such as `dscp ba-classifier { ... }`.
fn typed_children(block: &ConfigLine) -> impl Iterator<Item = (&str, &str, &ConfigLine)> {
    active_children(block).filter_map(|child| {
        let (kind, name) = split_keyword(&child.text);
        (!name.is_empty()).then(|| (kind, unquote(name), child))
    })
}

/// Code points of a list written `[ a b ]`, `[ a, b ]` or as a single value.
fn code_points(list: &str) -> Vec<String> {
    list_values(list)
        .into_iter()
        .flat_map(|value| value.split(',').map(str::to_string).collect::<Vec<_>>())
        .filter(|value| !value.is_empty())
        .collect()
}

/// Returns the `class-of-service` block, or `None` if there is none.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::class_of_service::class_of_service;
///
/// let config = juniper::parse_braces("class-of-service {\n    forwarding-classes {\n        queue 0 be;\n    }\n}\n");
/// let cos = class_of_service(&config).unwrap();
/// assert_eq!(cos.forwarding_classes[0].name, "be");
/// assert_eq!(cos.forwarding_classes[0].queue.as_deref(), Some("0"));
/// ```
pub fn class_of_service(config: &Config) -> Option<ClassOfService> {
    let cos = top_level(config, "class-of-service")?;
    let (interfaces, interface_sets) = parse_interfaces(cos);
    Some(ClassOfService {
        classifiers: parse_classifiers(cos),
        code_point_aliases: parse_code_point_aliases(cos),
        forwarding_classes: parse_forwarding_classes(cos),
        rewrite_rules: parse_rewrite_rules(cos),
        schedulers: parse_schedulers(cos),
        scheduler_maps: parse_scheduler_maps(cos),
        drop_profiles: parse_drop_profiles(cos),
        traffic_control_profiles: parse_traffic_control_profiles(cos),
        interfaces,
        interface_sets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    #[test]
    fn a_bare_class_of_service_block_has_nothing_set() {
        let config = juniper::parse_braces("class-of-service;\n");
        assert_eq!(class_of_service(&config), Some(ClassOfService::default()));
    }

    #[test]
    fn no_class_of_service_is_none() {
        let config = juniper::parse_braces("system {\n    host-name pe1;\n}\n");
        assert_eq!(class_of_service(&config), None);
    }

    #[test]
    fn code_point_lists_accept_commas() {
        assert_eq!(code_points("[ 101000, 101001 ]"), ["101000", "101001"]);
        assert_eq!(code_points("[101000,101001]"), ["101000", "101001"]);
        assert_eq!(code_points("000001"), ["000001"]);
        assert!(code_points("").is_empty());
    }
}
