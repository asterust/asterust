//! `interface-range`
//! `interfaces { interface-range <name> { ... } }`.
//!
//! # See also
//!
//! - [interface-range (QFX Series)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/interface-range-edit-interfaces-qfx-series.html)
//! - [member-range](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/member-range-edit-interfaces-qfx-series.html)

use super::{parse_interface, Interface};
use crate::{active_children, args_of, top_level};
use asterust::config::Config;

/// The interfaces `member-range` runs over.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MemberRange {
    pub first: String,
    pub last: String,
}

/// An `interface-range`: settings applied to a set of interfaces.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InterfaceRange {
    pub name: String,
    /// The `member` interface names, which may contain wildcards such as `ge-0/0/*`.
    pub members: Vec<String>,
    pub member_ranges: Vec<MemberRange>,
    /// The settings shared by the members, read like those of an interface; its name is the range name.
    pub settings: Interface,
}

/// Returns every `interface-range` under the top-level `interfaces` block.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::interfaces::interface_ranges;
///
/// let config = juniper::parse_braces(
///     "interfaces {\n    interface-range access {\n        member-range ge-0/0/0 to ge-0/0/23;\n        mtu 9192;\n    }\n}\n",
/// );
/// let ranges = interface_ranges(&config);
/// assert_eq!(ranges[0].name, "access");
/// assert_eq!(ranges[0].member_ranges[0].last, "ge-0/0/23");
/// assert_eq!(ranges[0].settings.mtu.as_deref(), Some("9192"));
/// ```
pub fn interface_ranges(config: &Config) -> Vec<InterfaceRange> {
    let Some(root) = top_level(config, "interfaces") else {
        return Vec::new();
    };
    active_children(root)
        .filter_map(|range| {
            let name = range.arg("interface-range")?.trim();
            let mut settings = parse_interface(range);
            settings.name = name.to_string();
            Some(InterfaceRange {
                name: name.to_string(),
                members: args_of(range, "member").into_iter().map(str::to_string).collect(),
                member_ranges: args_of(range, "member-range")
                    .into_iter()
                    .filter_map(|arg| {
                        let mut names = arg.split_whitespace().filter(|word| *word != "to");
                        Some(MemberRange {
                            first: names.next()?.to_string(),
                            last: names.next()?.to_string(),
                        })
                    })
                    .collect(),
                settings,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::interface_ranges;
    use asterust::config::juniper;

    // Not from documentation: written from the CLI Reference syntax pages. See the README "Sources".
    #[test]
    fn extracts_interface_ranges() {
        let ranges = interface_ranges(&juniper::parse_braces(
            r#"
interfaces {
    interface-range access {
        member ge-0/0/*;
        member xe-0/1/0;
        member-range ge-1/0/0 to ge-1/0/23;
        description "user ports";
        mtu 9192;
        ether-options {
            no-auto-negotiation;
            speed 1g;
        }
        unit 0 {
            family ethernet-switching;
        }
    }
    interface-range uplinks {
        member xe-0/2/0;
        disable;
    }
    ge-0/0/0 {
        mtu 1500;
    }
}
"#,
        ));
        assert_eq!(ranges.len(), 2);
        let access = &ranges[0];
        assert_eq!(access.name, "access");
        assert_eq!(access.members, ["ge-0/0/*", "xe-0/1/0"]);
        assert_eq!(access.member_ranges[0].first, "ge-1/0/0");
        assert_eq!(access.member_ranges[0].last, "ge-1/0/23");
        assert_eq!(access.settings.name, "access");
        assert_eq!(access.settings.description.as_deref(), Some("user ports"));
        assert_eq!(access.settings.mtu.as_deref(), Some("9192"));
        assert_eq!(
            access.settings.ether_options.as_ref().unwrap().speed.as_deref(),
            Some("1g")
        );
        assert_eq!(access.settings.units.len(), 1);
        assert!(ranges[1].settings.disabled);
        assert!(ranges[1].member_ranges.is_empty());
    }

    #[test]
    fn no_interface_ranges_without_the_block() {
        assert!(interface_ranges(&juniper::parse_braces("system {\n    host-name r1;\n}\n")).is_empty());
    }
}
