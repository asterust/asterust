//! `protocols`
//! `protocols { ... }`.
//!
//! # See also
//!
//! - [`[edit protocols]` hierarchy](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/topic-map/hierarchy-edit-protocols.html)

pub mod bgp;
pub mod connections;
pub mod dcbx;
pub mod evpn;
mod group_membership;
pub mod igmp;
pub mod isis;
pub mod l2vpn;
pub mod ldp;
pub mod link_management;
pub mod lldp;
pub mod lldp_med;
pub mod mld;
pub mod mpls;
pub mod ospf;
pub mod ospf3;
pub mod pcep;
pub mod pim;
pub mod rsvp;
pub mod source_packet_routing;
pub(crate) mod traceoptions;

pub use bgp::{
    AddPath, AddPathSend, Bgp, BgpBfd, BgpFamily, BgpGracefulRestart, BgpGroup, BgpMultipath, BgpNeighbor,
    BgpPeerOptions, DynamicNeighbor, EntropyLabel, FamilyGracefulRestart, LocalAs, Multihop, OutputQueuePriority,
    PathSelection, PeerAutoDiscovery, PrefixLimit, RemovePrivate,
};
pub use bgp::{BgpSrv6, BgpSrv6Locator, BgpSrv6MicroSid};
pub use connections::{
    ConnectionInterfaceSwitch, ConnectionLspSwitch, ConnectionP2mpReceiveSwitch, ConnectionP2mpTransmitSwitch,
    ConnectionRemoteInterfaceSwitch, Connections,
};
pub use dcbx::{Dcbx, DcbxApplications, DcbxEnhancedTransmissionSelection, DcbxInterface};
pub use evpn::{
    Evpn, EvpnAssistedReplication, EvpnDuplicateMacDetection, EvpnInterface, EvpnMacLimit, EvpnMacList,
    EvpnRemoteIpHostRoutes, EvpnVniOptions, EvpnVrfTarget,
};
pub use group_membership::{GroupMembership, MembershipInterface, MembershipStaticGroup, MembershipStaticSource};
pub use igmp::{Igmp, IgmpInterface};
pub use isis::{
    Isis, IsisBackupSpfOptions, IsisBfd, IsisDynamicOverload, IsisGracefulRestart, IsisInterface, IsisInterfaceLevel,
    IsisLevel, IsisOverload, IsisSourcePacketRouting, IsisSpfOptions, IsisTeFamily, IsisTopologies,
    IsisTrafficEngineering,
};
pub use l2vpn::{L2vpn, L2vpnBfd, L2vpnInterface, L2vpnOam, L2vpnOptions, L2vpnSite};
pub use ldp::{
    Ldp, LdpAutoTargetedSession, LdpDualTransport, LdpGracefulRestart, LdpInterface, LdpLinkProtection,
    LdpMakeBeforeBreak, LdpSession, LdpTargetedHello,
};
pub use link_management::{
    LinkManagement, LinkManagementControlChannel, LinkManagementLmpProtocol, LinkManagementPeer, LinkManagementTeLink,
    LinkManagementTeLinkInterface,
};
pub use lldp::{Lldp, LldpChassisId, LldpInterface};
pub use lldp_med::{CivicAddressElement, CivicLocation, LldpMed, LldpMedInterface, LldpMedLocation};
pub use mld::{Mld, MldInterface};
pub use mpls::{
    Mpls, MplsAdminGroup, MplsDiffservTe, MplsInterface, MplsLogUpdown, MplsPathMtu, MplsPollingProfile,
    MplsStatistics, MplsTeClass, MplsTrafficClass,
};
pub use ospf::{
    Ospf, OspfArea, OspfAreaRange, OspfAuthentication, OspfBackupSpfOptions, OspfBfd, OspfDatabaseProtection,
    OspfGracefulRestart, OspfInterface, OspfInterfaceTopology, OspfMd5Key, OspfNeighbor, OspfNssa, OspfOverload,
    OspfPostConvergenceLfa, OspfRealm, OspfSourcePacketRouting, OspfSpfOptions, OspfStub, OspfTopology,
    OspfTrafficEngineering, OspfVirtualLink,
};
pub use ospf3::Ospf3;
pub use pcep::{Pcep, PcepPce, PcepPceGroup, PcepPceType};
pub use pim::{
    Pim, PimAnycast, PimAnycastRp, PimAutoRp, PimBfd, PimBidirectionalRp, PimBootstrapFamily, PimDfElection,
    PimEmbeddedRp, PimFamily, PimGracefulRestart, PimInterface, PimLimits, PimLimitsFamily, PimLocalRp,
    PimLocalRpFamily, PimLocalRpOptions, PimMdt, PimMdtGroup, PimMdtSource, PimMultipleTriggeredJoins, PimMvpn,
    PimMvpnFamily, PimRp, PimRpfSelection, PimRpfSelectionEntry, PimRpfSource, PimStaticRp,
};
pub use rsvp::{Rsvp, RsvpBypass, RsvpGracefulRestart, RsvpInterface, RsvpLinkProtection, RsvpPreemption};
pub use source_packet_routing::{PathSegmentList, SegmentHop, SegmentList, SourcePacketRouting, SourceRoutingPath};
pub use traceoptions::{TraceFlag, Traceoptions};

use asterust::config::Config;

/// The `protocols` hierarchy of a configuration: one field per protocol that is read, `None` if it is not configured.
///
/// `l2vpn` is read per routing instance, see [`RoutingInstance`](crate::routing_instances::RoutingInstance).
///
/// # Examples
///
/// ```
/// use asterust::config::juniper;
/// use asterust_junos::protocols::protocols;
///
/// let config = juniper::parse_braces("protocols {\n    ospf {\n        area 0.0.0.0;\n    }\n}\n");
/// let protocols = protocols(&config);
/// assert_eq!(protocols.ospf.unwrap().areas[0].id, "0.0.0.0");
/// assert!(protocols.bgp.is_none());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Protocols {
    pub bgp: Option<Bgp>,
    pub connections: Option<Connections>,
    pub dcbx: Option<Dcbx>,
    pub evpn: Option<Evpn>,
    pub igmp: Option<Igmp>,
    pub isis: Option<Isis>,
    pub ldp: Option<Ldp>,
    pub link_management: Option<LinkManagement>,
    pub lldp: Option<Lldp>,
    pub lldp_med: Option<LldpMed>,
    pub mld: Option<Mld>,
    pub mpls: Option<Mpls>,
    pub ospf: Option<Ospf>,
    pub ospf3: Option<Ospf3>,
    pub pcep: Option<Pcep>,
    pub pim: Option<Pim>,
    pub rsvp: Option<Rsvp>,
    pub source_packet_routing: Option<SourcePacketRouting>,
}

/// Reads every supported protocol of the `protocols` block of `config`.
pub fn protocols(config: &Config) -> Protocols {
    Protocols {
        bgp: bgp::bgp(config),
        connections: connections::connections(config),
        dcbx: dcbx::dcbx(config),
        evpn: evpn::evpn(config),
        igmp: igmp::igmp(config),
        isis: isis::isis(config),
        ldp: ldp::ldp(config),
        link_management: link_management::link_management(config),
        lldp: lldp::lldp(config),
        lldp_med: lldp_med::lldp_med(config),
        mld: mld::mld(config),
        mpls: mpls::mpls(config),
        ospf: ospf::ospf(config),
        ospf3: ospf3::ospf3(config),
        pcep: pcep::pcep(config),
        pim: pim::pim(config),
        rsvp: rsvp::rsvp(config),
        source_packet_routing: source_packet_routing::source_packet_routing(config),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asterust::config::juniper;

    #[test]
    fn reads_each_configured_protocol_and_leaves_the_rest_none() {
        let config = juniper::parse_braces(
            "protocols {\n    bgp {\n        group IBGP {\n            type internal;\n        }\n    }\n    mpls {\n        interface all;\n    }\n    pcep {\n        pce pce1 {\n            destination-port 4189;\n        }\n    }\n    lldp {\n        interface all;\n    }\n}\n",
        );
        let protocols = protocols(&config);
        assert_eq!(protocols.bgp.unwrap().groups[0].name, "IBGP");
        assert_eq!(protocols.mpls.unwrap().interfaces[0].name, "all");
        assert_eq!(protocols.pcep.unwrap().pces[0].name, "pce1");
        assert_eq!(protocols.lldp.unwrap().interfaces[0].name, "all");
        assert!(protocols.ospf.is_none() && protocols.isis.is_none() && protocols.rsvp.is_none());
    }

    #[test]
    fn no_protocols_block_gives_an_empty_value() {
        let config = juniper::parse_braces("system {\n    host-name pe1;\n}\n");
        assert_eq!(protocols(&config), Protocols::default());
    }
}
