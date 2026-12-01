//! `subscriber-management`
//! `system { services { subscriber-management { ... } } }`.
//!
//! # See also
//!
//! - [external-management](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/external-management-edit-system-services-subscriber-management.html)
//! - [inline-napt (subscriber-management)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/inline-napt-edit-system-services-subscriber-management.html)
//! - [maintain-subscriber (Subscriber Management)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/maintain-subscriber-edit-system-services.html)
//! - [interface-delete (Subscriber Management or DHCP Client Management)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-delete-edit-system-services.html)
//! - [overrides (Enhanced Subscriber Management)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/overrides-edit-enhanced-universal-edge.html)
//! - [event (Enhanced Subscriber Management)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/event-edit-system-services-subscriber-management-overrides.html)
//! - [no-unsolicited-ra (Enhanced Subscriber Management)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/no-unsolicited-ra-edit-enhanced-universal-edge-overrides.html)
//! - [layer2-liveness-detection (Receive)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/layer2-liveness-detection-edit-subscriber-management.html)
//! - [shmlog (Shared Memory Log)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/shmlog-config-edit-system-services-subscriber-management-overrides.html)
//! - [enable (Enhanced Subscriber Management)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/enable-edit-enhanced-universal-edge.html)
//! - [subscriber-management](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/subscriber-management-edit-system-services.html)

use crate::protocols::traceoptions::{parse_traceoptions, Traceoptions};
use crate::{
    active_children, arg_of, args_of, child_block, has_leaf, list_values, named_children, statements, value_after,
};
use asterust::config::ConfigLine;

/// An `interface <name>` of a subscriber-management `redundancy` block. The `shared-key` is read only with the
/// `secrets` feature.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RedundancyInterface {
    pub name: String,
    /// `None` unless the `secrets` feature is enabled.
    pub shared_key: Option<crate::Secret>,
    pub local_inet_address: Option<String>,
    pub local_inet6_address: Option<String>,
    pub virtual_inet_address: Option<String>,
    pub virtual_inet6_address: Option<String>,
}

/// The `redundancy` block of `subscriber-management`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SubscriberRedundancy {
    pub interfaces: Vec<RedundancyInterface>,
    pub no_advertise_routes_on_backup: bool,
    /// `pseudo-wire` and `vrrp`.
    pub protocols: Vec<String>,
}

/// The `external-management` block of `subscriber-management`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExternalManagement {
    /// The underlying interfaces of external management.
    pub interfaces: Vec<String>,
    /// From `stacked-vlans { dynamic-profile }`.
    pub stacked_vlans_dynamic_profile: Option<String>,
    /// From `vlans { dynamic-profile }`.
    pub vlans_dynamic_profile: Option<String>,
    /// From `vlans { l2bsa-dynamic-profile }`.
    pub vlans_l2bsa_dynamic_profile: Option<String>,
}

/// A routing instance of `inline-napt { routing-instance-pool-map }`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InlineNaptPool {
    pub routing_instance: String,
    pub pool: Option<String>,
}

/// An `interfaces family <inet | inet6>` block of the subscriber-management `overrides`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct OverrideFamily {
    /// `inet` or `inet6`.
    pub family: String,
    pub layer2_liveness_detection: bool,
    pub ipoe_dynamic_arp_enable: bool,
    pub receive_gratuitous_arp: bool,
}

/// The `shmlog` block of the subscriber-management `overrides`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Shmlog {
    pub disable: bool,
    pub file: Option<String>,
    pub files: Option<String>,
    pub size: Option<String>,
    /// `filtering { enable; }`.
    pub filtering_enabled: bool,
    /// `debug`, `info` or `notice`.
    pub log_type: Option<String>,
    /// The `log-name` entries (`all` or a name) with their options, e.g. `("authd", ["detail"])`.
    pub log_names: Vec<(String, Vec<String>)>,
}

/// The `overrides` block of `subscriber-management`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SubscriberOverrides {
    /// `master` or `standby`, from `event { catastrophic-failure { reboot } }`.
    pub catastrophic_failure_reboot: Option<String>,
    pub force_show_arp_resolve: bool,
    pub interface_families: Vec<OverrideFamily>,
    pub no_unsolicited_ra: bool,
    pub ra_initial_interval_max: Option<String>,
    pub ra_initial_interval_min: Option<String>,
    pub shmlog: Option<Shmlog>,
}

/// The `system services subscriber-management` settings.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SubscriberManagement {
    pub enable: bool,
    /// `cgnat` is configured.
    pub cgnat: bool,
    pub enforce_strict_scale_limit_license: bool,
    pub gres_route_flush_delay: Option<String>,
    pub redundancy: Option<SubscriberRedundancy>,
    pub external_management: Option<ExternalManagement>,
    pub inline_napt: Vec<InlineNaptPool>,
    /// `maintain-subscriber { interface-delete; }`.
    pub maintain_subscriber_interface_delete: bool,
    pub overrides: Option<SubscriberOverrides>,
    pub traceoptions: Option<Traceoptions>,
}

fn parse_shmlog(shmlog: &ConfigLine) -> Shmlog {
    let file = arg_of(shmlog, "file");
    let words: Vec<&str> = file.map(|f| f.split_whitespace().collect()).unwrap_or_default();
    Shmlog {
        disable: has_leaf(shmlog, "disable"),
        file: words.first().map(|w| w.to_string()),
        files: value_after(&words, "files"),
        size: value_after(&words, "size"),
        filtering_enabled: statements(shmlog, "filtering").contains(&"enable"),
        log_type: arg_of(shmlog, "log-type").map(str::to_string),
        log_names: child_block(shmlog, "log-name")
            .map(|names| {
                active_children(names)
                    .map(|name| {
                        let mut words = name.text.split_whitespace();
                        let first = words.next().unwrap_or_default().to_string();
                        let options = words
                            .map(str::to_string)
                            .chain(active_children(name).map(|o| o.text.clone()))
                            .collect();
                        (first, options)
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn parse_overrides(overrides: &ConfigLine) -> SubscriberOverrides {
    SubscriberOverrides {
        catastrophic_failure_reboot: child_block(overrides, "event")
            .and_then(|event| child_block(event, "catastrophic-failure"))
            .and_then(|failure| arg_of(failure, "reboot"))
            .map(str::to_string),
        force_show_arp_resolve: has_leaf(overrides, "force-show-arp-resolve"),
        interface_families: child_block(overrides, "interfaces")
            .map(|interfaces| {
                named_children(interfaces, "family")
                    .map(|(family, block)| OverrideFamily {
                        family: family.to_string(),
                        layer2_liveness_detection: has_leaf(block, "layer2-liveness-detection"),
                        ipoe_dynamic_arp_enable: has_leaf(block, "ipoe-dynamic-arp-enable"),
                        receive_gratuitous_arp: has_leaf(block, "receive-gratuitous-arp"),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        no_unsolicited_ra: has_leaf(overrides, "no-unsolicited-ra"),
        ra_initial_interval_max: arg_of(overrides, "ra-initial-interval-max").map(str::to_string),
        ra_initial_interval_min: arg_of(overrides, "ra-initial-interval-min").map(str::to_string),
        shmlog: child_block(overrides, "shmlog").map(parse_shmlog),
    }
}

pub(super) fn parse_subscriber_management(management: &ConfigLine) -> SubscriberManagement {
    SubscriberManagement {
        enable: has_leaf(management, "enable"),
        cgnat: child_block(management, "cgnat").is_some(),
        enforce_strict_scale_limit_license: has_leaf(management, "enforce-strict-scale-limit-license"),
        gres_route_flush_delay: arg_of(management, "gres-route-flush-delay").map(str::to_string),
        external_management: child_block(management, "external-management").map(|external| ExternalManagement {
            interfaces: args_of(external, "interface")
                .into_iter()
                .flat_map(list_values)
                .collect(),
            stacked_vlans_dynamic_profile: child_block(external, "stacked-vlans")
                .and_then(|vlans| arg_of(vlans, "dynamic-profile"))
                .map(str::to_string),
            vlans_dynamic_profile: child_block(external, "vlans")
                .and_then(|vlans| arg_of(vlans, "dynamic-profile"))
                .map(str::to_string),
            vlans_l2bsa_dynamic_profile: child_block(external, "vlans")
                .and_then(|vlans| arg_of(vlans, "l2bsa-dynamic-profile"))
                .map(str::to_string),
        }),
        inline_napt: child_block(management, "inline-napt")
            .and_then(|napt| child_block(napt, "routing-instance-pool-map"))
            .map(|map| {
                named_children(map, "routing-instance")
                    .map(|(name, instance)| InlineNaptPool {
                        routing_instance: name.to_string(),
                        pool: arg_of(instance, "pool").map(str::to_string),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        maintain_subscriber_interface_delete: child_block(management, "maintain-subscriber")
            .is_some_and(|maintain| has_leaf(maintain, "interface-delete")),
        overrides: child_block(management, "overrides").map(parse_overrides),
        traceoptions: parse_traceoptions(management),
        redundancy: child_block(management, "redundancy").map(|redundancy| SubscriberRedundancy {
            interfaces: named_children(redundancy, "interface")
                .map(|(name, interface)| RedundancyInterface {
                    name: name.to_string(),
                    shared_key: crate::secret_value(arg_of(interface, "shared-key")),
                    local_inet_address: arg_of(interface, "local-inet-address").map(str::to_string),
                    local_inet6_address: arg_of(interface, "local-inet6-address").map(str::to_string),
                    virtual_inet_address: arg_of(interface, "virtual-inet-address").map(str::to_string),
                    virtual_inet6_address: arg_of(interface, "virtual-inet6-address").map(str::to_string),
                })
                .collect(),
            no_advertise_routes_on_backup: has_leaf(redundancy, "no-advertise-routes-on-backup"),
            protocols: child_block(redundancy, "protocol")
                .map(|protocol| active_children(protocol).map(|p| p.text.clone()).collect())
                .unwrap_or_default(),
        }),
    }
}
