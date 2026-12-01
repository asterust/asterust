//! `application-maps`
//! `policy-options { application-maps <name> { application <name> code-points [ ... ]; } }`.
//!
//! The maps from applications to IEEE 802.1p code points that DCBX advertises.
//!
//! # See also
//!
//! - [application-maps](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/application-maps-edit-policy-options.html)
//! - [application (Application Maps)](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/application-edit-polticy-options-application-maps.html)
//! - [code-points](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/code-points-edit-policy-options-application-maps.html)
//! - [Example: Configuring DCBX Application Protocol TLV Exchange](https://networkingdocs.hpe.com/documentation/us/en/software/junos/traffic-mgmt-qfx/topics/example/dcbx-application-tlv-exchange-configuring.html), for the examples behind the tests

use crate::{list_values, named_children, split_name};
use asterust::config::ConfigLine;

/// An `application <name>` of an application map, with its code points.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApplicationMapEntry {
    pub name: String,
    /// The aliases or bit patterns of `code-points`, e.g. `["001", "101"]`.
    pub code_points: Vec<String>,
}

/// An `application-maps <name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApplicationMap {
    pub name: String,
    pub applications: Vec<ApplicationMapEntry>,
}

fn parse_entry(entry: &ConfigLine) -> Option<ApplicationMapEntry> {
    // Written `application <name> code-points <points>;` on one line or with a `code-points` child.
    let (name, rest) = split_name(entry.arg("application")?);
    let children = entry.children.iter().map(|c| c.text.as_str());
    let statement = std::iter::once(rest).chain(children).collect::<Vec<_>>().join(" ");
    let points = statement.trim().strip_prefix("code-points").unwrap_or_default();
    Some(ApplicationMapEntry {
        name: name.to_string(),
        code_points: list_values(points),
    })
}

pub(super) fn parse_application_map(name: &str, map: &ConfigLine) -> ApplicationMap {
    ApplicationMap {
        name: name.to_string(),
        applications: crate::active_children(map).filter_map(parse_entry).collect(),
    }
}

pub(super) fn parse_application_maps(root: &ConfigLine) -> Vec<ApplicationMap> {
    named_children(root, "application-maps")
        .map(|(name, map)| parse_application_map(name, map))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::policy_options::policy_options;
    use asterust::config::juniper;

    // Adapted from the Traffic Management User Guide (QFX Series Switches and EX4600 Switches), Example: Configuring DCBX
    // Application Protocol TLV Exchange (the `show policy-options application-maps` output); see the README "Sources".
    #[test]
    fn reads_the_guide_application_maps() {
        let options = policy_options(&juniper::parse_braces(
            r#"
policy-options {
    application-maps dcbx-iscsi-fcoe-app-map {
        application iSCSI code-points 111;
        application FCoE code-points 011;
    }
    application-maps dcbx-iscsi-ptp-app-map {
        application iSCSI code-points 111;
        application PTP code-points [ 001 101 ];
    }
}
"#,
        ))
        .unwrap();
        assert_eq!(options.application_maps.len(), 2);
        let first = &options.application_maps[0];
        assert_eq!(first.name, "dcbx-iscsi-fcoe-app-map");
        assert_eq!(first.applications[0].name, "iSCSI");
        assert_eq!(first.applications[0].code_points, ["111"]);
        assert_eq!(first.applications[1].code_points, ["011"]);
        let second = &options.application_maps[1];
        assert_eq!(second.applications[1].name, "PTP");
        assert_eq!(second.applications[1].code_points, ["001", "101"]);
    }
}
