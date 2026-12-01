//! `targeted-options`
//! `interfaces { ps<n> | ae<n> { targeted-options { ... } } }`.
//!
//! # See also
//!
//! - [targeted-options (PS Interface)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/targeted-options-ps-interfaces.html)
//! - [targeted-options (Manual Targeting)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interfaces-aggregated-ether-options-targeted-options.html)
//! - [logical-interface-fpc-redundancy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/logical-interface-fpc-redundancy-ps-interfaces.html)
//! - [rebalance-subscriber-granularity](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/rebalance-subscriber-granularity-ps-interfaces.html)

use super::aggregated_ether_options::{parse_rebalance_periodic, RebalancePeriodic};
use crate::{active_children, arg_of, child_block, has_leaf};
use asterust::config::ConfigLine;

/// The `targeted-options` of a pseudowire subscriber or aggregated Ethernet interface.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TargetedOptions {
    pub logical_interface_chassis_redundancy: bool,
    pub logical_interface_fpc_redundancy: bool,
    pub rebalance_periodic: Option<RebalancePeriodic>,
    /// `rebalance-subscriber-granularity` is configured.
    pub rebalance_subscriber_granularity: bool,
    /// A value written after `rebalance-subscriber-granularity`, if any.
    pub rebalance_subscriber_granularity_value: Option<String>,
    pub single_targeted_link: bool,
    /// `auto` or `manual`, from `type`.
    pub target_type: Option<String>,
}

pub(in crate::interfaces) fn parse_targeted_options(options: &ConfigLine) -> TargetedOptions {
    let granularity = active_children(options)
        .find(|c| c.text == "rebalance-subscriber-granularity" || c.arg("rebalance-subscriber-granularity").is_some());
    TargetedOptions {
        logical_interface_chassis_redundancy: has_leaf(options, "logical-interface-chassis-redundancy"),
        logical_interface_fpc_redundancy: has_leaf(options, "logical-interface-fpc-redundancy"),
        rebalance_periodic: active_children(options)
            .find(|c| c.text == "rebalance-periodic" || c.arg("rebalance-periodic").is_some())
            .map(parse_rebalance_periodic),
        rebalance_subscriber_granularity: granularity.is_some(),
        rebalance_subscriber_granularity_value: granularity
            .and_then(|c| c.arg("rebalance-subscriber-granularity"))
            .map(str::to_string),
        single_targeted_link: has_leaf(options, "single-targeted-link"),
        target_type: arg_of(options, "type").map(str::to_string).or_else(|| {
            child_block(options, "type")?
                .children
                .first()
                .map(|mode| mode.text.clone())
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::interfaces::interfaces;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn extracts_targeted_options() {
        let ifaces = interfaces(&juniper::parse_braces(
            r#"
interfaces {
    ps0 {
        targeted-options {
            logical-interface-chassis-redundancy;
            logical-interface-fpc-redundancy;
            rebalance-periodic {
                interval 12;
                start-time 03:00;
            }
            rebalance-subscriber-granularity;
            single-targeted-link;
            type {
                manual;
            }
        }
    }
    ae1 {
        aggregated-ether-options {
            logical-interface-fpc-redundancy;
            targeted-options {
                logical-interface-chassis-redundancy;
                rebalance-subscriber-granularity 5;
                type auto;
            }
        }
    }
    ps1 {
        targeted-options;
    }
}
"#,
        ));
        let ps = ifaces[0].targeted_options.as_ref().unwrap();
        assert!(ps.logical_interface_chassis_redundancy && ps.logical_interface_fpc_redundancy);
        let rebalance = ps.rebalance_periodic.as_ref().unwrap();
        assert_eq!(rebalance.interval.as_deref(), Some("12"));
        assert_eq!(rebalance.time.as_deref(), Some("03:00"));
        assert!(ps.rebalance_subscriber_granularity && ps.rebalance_subscriber_granularity_value.is_none());
        assert!(ps.single_targeted_link);
        assert_eq!(ps.target_type.as_deref(), Some("manual"));

        let ae = ifaces[1].aggregated_ether_options.as_ref().unwrap();
        assert!(ae.logical_interface_fpc_redundancy);
        let targeted = ae.targeted_options.as_ref().unwrap();
        assert!(targeted.logical_interface_chassis_redundancy && !targeted.logical_interface_fpc_redundancy);
        assert!(targeted.rebalance_subscriber_granularity);
        assert_eq!(targeted.rebalance_subscriber_granularity_value.as_deref(), Some("5"));
        assert_eq!(targeted.target_type.as_deref(), Some("auto"));
        assert!(targeted.rebalance_periodic.is_none() && !targeted.single_targeted_link);

        let bare = ifaces[2].targeted_options.as_ref().unwrap();
        assert!(bare.target_type.is_none() && !bare.rebalance_subscriber_granularity);
    }
}
