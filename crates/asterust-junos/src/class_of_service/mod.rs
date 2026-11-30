//! `class-of-service`
//! `class-of-service { ... }`.
//!
//! This reads the definitions (classifiers, code-point aliases, forwarding classes, rewrite rules, schedulers,
//! scheduler maps, drop profiles and traffic-control profiles), their application to `interfaces`,
//! `interface-set` and `routing-instances`, and the forwarding policy, virtual channels, host-outbound-traffic,
//! fragmentation maps, restricted queues, forwarding class sets, loss-priority maps and system defaults, and the
//! platform statements (shared buffers, congestion notification, adaptive shapers, adjustment control profiles,
//! application traffic control, `options`, `fabric` and `multi-destination`).
//!
//! # See also
//!
//! - [`[edit class-of-service]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-class-of-service.html)

mod application_traffic_control;
mod buffer;
mod classifier;
mod code_point_alias;
mod congestion_notification;
mod drop_profile;
mod forwarding_class;
mod forwarding_class_set;
mod forwarding_policy;
mod fragmentation_map;
mod host_outbound_traffic;
mod interface;
mod loss_priority_map;
mod platform;
mod rewrite_rule;
mod routing_instance;
mod scheduler;
mod scheduler_map;
mod traffic_control_profile;
mod virtual_channel;

pub use application_traffic_control::{
    AppQosRule, AppQosRuleSet, ApplicationTrafficControl, RateLimiter, RuleRateLimit,
};
pub use buffer::{
    BufferPartition, DedicatedBuffer, DedicatedBufferProfile, DynamicThresholdProfile, PriorityGroupThreshold,
    SharedBuffer, SharedBufferDirection,
};
pub use classifier::{Classifier, ClassifierClass, ClassifierEntry};
pub use code_point_alias::CodePointAlias;
pub use congestion_notification::{
    CongestionNotificationProfile, DropCongestionNotification, MplsEcnEntry, NotificationInput, NotificationOutput,
    PfcWatchdog,
};
pub use drop_profile::{DropPoint, DropProfile, DropProfileInterpolation};
pub use forwarding_class::ForwardingClass;
pub use forwarding_class_set::{ForwardingClassSet, RestrictedQueue};
pub use forwarding_policy::{ForwardingPolicy, ForwardingPolicyClass, NextHopMap, NextHopMapClass};
pub use fragmentation_map::{FragmentationClass, FragmentationMap};
pub use host_outbound_traffic::HostOutboundTraffic;
pub use interface::{AppliedMapping, AppliedProfile, CosBinding, CosInterface, CosInterfaceSet, CosSettings, CosUnit};
pub use loss_priority_map::LossPriorityMap;
pub use platform::{
    AdaptiveShaper, AdaptiveShaperTrigger, AdjustmentApplication, AdjustmentControlProfile, CosOptions, FabricScheduler,
};
pub use rewrite_rule::{RewriteClass, RewriteEntry, RewriteRule};
pub use routing_instance::{CosRoutingInstance, SystemDefaults};
pub use scheduler::{DropProfileMap, Scheduler, SchedulerRate};
pub use scheduler_map::{SchedulerMap, SchedulerMapEntry};
pub use traffic_control_profile::{OverheadAccounting, ProfileRate, TrafficControlProfile};
pub use virtual_channel::{VirtualChannel, VirtualChannelGroup};

use crate::protocols::traceoptions::{parse_traceoptions, Traceoptions};
use crate::{active_children, has_leaf, list_values, split_keyword, top_level, unquote};
use application_traffic_control::parse_application_traffic_control;
use asterust::config::{Config, ConfigLine};
use buffer::{
    parse_dedicated_buffer, parse_dedicated_buffer_profiles, parse_dynamic_threshold_profiles, parse_shared_buffer,
};
use classifier::parse_classifiers;
use code_point_alias::parse_code_point_aliases;
use congestion_notification::{
    parse_congestion_notification_profiles, parse_drop_congestion_notification, parse_mpls_ecn_map,
};
use drop_profile::parse_drop_profiles;
use forwarding_class::parse_forwarding_classes;
use forwarding_class_set::{parse_forwarding_class_sets, parse_restricted_queues};
use forwarding_policy::parse_forwarding_policy;
use fragmentation_map::parse_fragmentation_maps;
use host_outbound_traffic::parse_host_outbound_traffic;
use interface::parse_interfaces;
use loss_priority_map::parse_loss_priority_maps;
use platform::{
    parse_adaptive_shapers, parse_adjustment_control_profiles, parse_fabric, parse_multi_destination, parse_options,
};
use rewrite_rule::parse_rewrite_rules;
use routing_instance::{parse_routing_instances, parse_system_defaults};
use scheduler::parse_schedulers;
use scheduler_map::parse_scheduler_maps;
use traffic_control_profile::parse_traffic_control_profiles;
use virtual_channel::{parse_virtual_channel_groups, parse_virtual_channels};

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
    pub routing_instances: Vec<CosRoutingInstance>,
    pub virtual_channels: Vec<String>,
    pub virtual_channel_groups: Vec<VirtualChannelGroup>,
    pub forwarding_policy: Option<ForwardingPolicy>,
    pub forwarding_class_sets: Vec<ForwardingClassSet>,
    pub restricted_queues: Vec<RestrictedQueue>,
    pub fragmentation_maps: Vec<FragmentationMap>,
    pub loss_priority_maps: Vec<LossPriorityMap>,
    pub loss_priority_rewrites: Vec<LossPriorityMap>,
    pub host_outbound_traffic: Option<HostOutboundTraffic>,
    pub system_defaults: Option<SystemDefaults>,
    pub traceoptions: Option<Traceoptions>,
    pub tri_color: bool,
    pub copy_plp_all: bool,
    pub shared_buffer: Option<SharedBuffer>,
    pub dedicated_buffer: Option<DedicatedBuffer>,
    pub dedicated_buffer_profiles: Vec<DedicatedBufferProfile>,
    pub dynamic_threshold_profiles: Vec<DynamicThresholdProfile>,
    pub congestion_notification_profiles: Vec<CongestionNotificationProfile>,
    pub drop_congestion_notification: Option<DropCongestionNotification>,
    pub mpls_ecn_map: Vec<MplsEcnEntry>,
    pub options: Option<CosOptions>,
    /// The `classifiers` of `multi-destination`.
    pub multi_destination_classifiers: Vec<AppliedMapping>,
    /// The `fabric scheduler-map` entries.
    pub fabric: Vec<FabricScheduler>,
    pub adaptive_shapers: Vec<AdaptiveShaper>,
    pub adjustment_control_profiles: Vec<AdjustmentControlProfile>,
    pub application_traffic_control: Option<ApplicationTrafficControl>,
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
        routing_instances: parse_routing_instances(cos),
        virtual_channels: parse_virtual_channels(cos),
        virtual_channel_groups: parse_virtual_channel_groups(cos),
        forwarding_policy: parse_forwarding_policy(cos),
        forwarding_class_sets: parse_forwarding_class_sets(cos),
        restricted_queues: parse_restricted_queues(cos),
        fragmentation_maps: parse_fragmentation_maps(cos),
        loss_priority_maps: parse_loss_priority_maps(cos, "loss-priority-maps"),
        loss_priority_rewrites: parse_loss_priority_maps(cos, "loss-priority-rewrites"),
        host_outbound_traffic: parse_host_outbound_traffic(cos),
        system_defaults: parse_system_defaults(cos),
        traceoptions: parse_traceoptions(cos),
        tri_color: has_leaf(cos, "tri-color"),
        copy_plp_all: has_leaf(cos, "copy-plp-all"),
        shared_buffer: parse_shared_buffer(cos),
        dedicated_buffer: parse_dedicated_buffer(cos),
        dedicated_buffer_profiles: parse_dedicated_buffer_profiles(cos),
        dynamic_threshold_profiles: parse_dynamic_threshold_profiles(cos),
        congestion_notification_profiles: parse_congestion_notification_profiles(cos),
        drop_congestion_notification: parse_drop_congestion_notification(cos),
        mpls_ecn_map: parse_mpls_ecn_map(cos),
        options: parse_options(cos),
        multi_destination_classifiers: parse_multi_destination(cos),
        fabric: parse_fabric(cos),
        adaptive_shapers: parse_adaptive_shapers(cos),
        adjustment_control_profiles: parse_adjustment_control_profiles(cos),
        application_traffic_control: parse_application_traffic_control(cos),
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

    // Not from documentation: written from the CLI Reference. See the README "Sources".
    #[test]
    fn reads_the_global_flags_and_traceoptions() {
        let config = juniper::parse_braces(
            "class-of-service {\n    tri-color;\n    copy-plp-all;\n    traceoptions {\n        file cos.log size 1m;\n        flag all;\n    }\n}\n",
        );
        let cos = class_of_service(&config).unwrap();
        assert!(cos.tri_color && cos.copy_plp_all);
        let trace = cos.traceoptions.unwrap();
        assert_eq!(trace.file.as_deref(), Some("cos.log"));
        assert_eq!(trace.flags[0].name, "all");
        let bare = class_of_service(&juniper::parse_braces("class-of-service;\n")).unwrap();
        assert!(!bare.tri_color && !bare.copy_plp_all && bare.traceoptions.is_none());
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
