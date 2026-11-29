//! Bundles one parsed Junos configuration with every supported view as a getter.

use crate::firewall::{firewall, Firewall};
use crate::interfaces::{interfaces, Interface};
use crate::policy_options::{policy_options, PolicyOptions};
use crate::protocols::bgp::{bgp, Bgp};
use crate::protocols::isis::{isis, Isis};
use crate::protocols::ospf::{ospf, Ospf};
use crate::protocols::ospf3::{ospf3, Ospf3};
use crate::routing_instances::{routing_instances, RoutingInstance};
use crate::routing_options::{routing_options, RoutingOptions};
use crate::system::{system, System};
use asterust::config::{juniper, Config};

/// Holds a parsed Junos `show configuration` (brace format) and exposes each supported view.
///
/// # Examples
///
/// ```
/// use asterust_junos::JunosDevice;
///
/// let device = JunosDevice::parse("system {\n    host-name pe1;\n}\n");
/// assert_eq!(device.system().unwrap().host_name.as_deref(), Some("pe1"));
/// assert!(device.bgp().is_none());
/// ```
#[derive(Clone, Debug)]
pub struct JunosDevice {
    config: Config,
}

impl JunosDevice {
    /// Parses raw brace-format `show configuration` text.
    pub fn parse(config_text: &str) -> Self {
        Self::from_config(juniper::parse_braces(config_text))
    }

    /// Wraps an already-parsed [`Config`].
    pub fn from_config(config: Config) -> Self {
        Self { config }
    }

    /// Returns the underlying generic config tree.
    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn interfaces(&self) -> Vec<Interface> {
        interfaces(&self.config)
    }

    pub fn ospf(&self) -> Option<Ospf> {
        ospf(&self.config)
    }

    pub fn ospf3(&self) -> Option<Ospf3> {
        ospf3(&self.config)
    }

    pub fn bgp(&self) -> Option<Bgp> {
        bgp(&self.config)
    }

    pub fn isis(&self) -> Option<Isis> {
        isis(&self.config)
    }

    pub fn routing_instances(&self) -> Vec<RoutingInstance> {
        routing_instances(&self.config)
    }

    pub fn routing_options(&self) -> Option<RoutingOptions> {
        routing_options(&self.config)
    }

    pub fn policy_options(&self) -> Option<PolicyOptions> {
        policy_options(&self.config)
    }

    pub fn firewall(&self) -> Option<Firewall> {
        firewall(&self.config)
    }

    pub fn system(&self) -> Option<System> {
        system(&self.config)
    }
}

impl asterust::device::Device for JunosDevice {
    fn parse(config_text: &str) -> Self {
        Self::parse(config_text)
    }

    fn from_config(config: Config) -> Self {
        Self::from_config(config)
    }

    fn config(&self) -> &Config {
        Self::config(self)
    }
}
