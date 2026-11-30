//! `services`
//! `services { ... }`.
//!
//! # See also
//!
//! - [`[edit services]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-services.html)

pub mod monitoring;
pub mod rpm;

pub use monitoring::Monitoring;
pub use rpm::Rpm;

use crate::{child_block, top_level};
use asterust::config::Config;
use monitoring::parse_monitoring;
use rpm::parse_rpm;

/// The top-level `services` configuration. Only `rpm` and, for Junos OS Evolved, `monitoring` are read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Services {
    pub rpm: Option<Rpm>,
    /// Junos OS Evolved only; Junos OS has `rpm`.
    pub monitoring: Option<Monitoring>,
}

/// Returns the top-level `services` block, or `None` if there is none.
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::services::services;
///
/// let config = juniper::parse_braces("services {\n    rpm {\n        twamp {\n            server {\n                port 862;\n            }\n        }\n    }\n}\n");
/// let twamp = services(&config).unwrap().rpm.unwrap().twamp.unwrap();
/// assert_eq!(twamp.server.unwrap().port.as_deref(), Some("862"));
/// ```
pub fn services(config: &Config) -> Option<Services> {
    let root = top_level(config, "services")?;
    Some(Services {
        rpm: child_block(root, "rpm").map(parse_rpm),
        monitoring: child_block(root, "monitoring").map(parse_monitoring),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    #[test]
    fn no_services_is_none() {
        assert_eq!(
            services(&juniper::parse_braces("system {\n    host-name r1;\n}\n")),
            None
        );
    }

    #[test]
    fn services_without_rpm_has_none() {
        let config = juniper::parse_braces("services {\n    flow-monitoring;\n}\n");
        assert_eq!(services(&config).unwrap().rpm, None);
    }
}
