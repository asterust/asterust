# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.19](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.18...asterust-junos-v0.5.19) - 2026-12-15

### Added

- *(junos)* read bridge-domains
- *(junos)* read multicast-snooping-options

## [0.5.18](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.17...asterust-junos-v0.5.18) - 2026-12-10

### Added

- *(junos)* read ethernet-switching-options secure-access-port
- *(junos)* read redundant-trunk-group, unknown-unicast-forwarding, voip and static
- *(junos)* read analyzers (port mirroring)
- *(junos)* read ethernet-switching-options storm-control
- *(junos)* read ethernet-switching-options
- *(junos)* read the vlans mac-limit
- *(junos)* read vlans dot1q-tunneling
- *(junos)* read vlans switch-options
- *(junos)* read switch-options
- *(junos)* read the vlans of routing instances
- *(junos)* read vlans vxlan

## [0.5.17](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.16...asterust-junos-v0.5.17) - 2026-12-03

### Added

- *(junos)* read vlans forwarding-options dhcp-security

### Other

- Merge pull request #268 from asterust/feat/junos-vlans-dhcp-security

## [0.5.16](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.15...asterust-junos-v0.5.16) - 2026-12-03

### Added

- *(junos)* read the forwarding-options of vlans with fip-security, filter and flood
- *(junos)* read the core statements of vlans

### Other

- Merge pull request #265 from asterust/feat/junos-vlans

## [0.5.15](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.14...asterust-junos-v0.5.15) - 2026-12-01

### Added

- *(junos)* read services rpm rfc2544-benchmarking
- *(junos)* read services rpm bgp, probe-server, probe-limit and traceoptions
- *(junos)* read services rpm probe
- *(junos)* read the rpm statement of interface units
- *(junos)* read protocols pim of routing instances with mdt and mvpn
- *(junos)* read protocols pim rpf-selection
- *(junos)* read the per-family limits of pim sglimit and register-limit and rp group-rp-mapping
- *(junos)* read protocols dcbx and the DCBX application statements
- *(junos)* read forwarding-options hash-key and non-labelled-next-hop
- *(junos)* read the CCC, TCC and pseudowire headend interface statements
- *(junos)* read protocols connections

### Other

- *(junos)* add the missing Fixtures column to three sources rows
- Merge pull request #253 from asterust/feat/junos-interfaces-pwht-tcc
- Merge pull request #252 from asterust/feat/junos-connections

## [0.5.14](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.13...asterust-junos-v0.5.14) - 2026-12-01

### Added

- *(junos)* read rsvp peer-interface and the GMPLS bidirectional statements
- *(junos)* read lsp-attributes of an MPLS label-switched path
- *(junos)* read protocols link-management

### Other

- Merge pull request #250 from asterust/feat/junos-rsvp-gmpls-peer-interface
- Merge pull request #249 from asterust/feat/junos-mpls-lsp-attributes
- Merge pull request #248 from asterust/feat/junos-link-management

## [0.5.13](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.12...asterust-junos-v0.5.13) - 2026-12-01

### Added

- *(junos)* read lldp inside routing instances and LLDP interface lists
- *(junos)* read more tunnel statements of an interface unit
- *(junos)* read more family statements of an interface unit
- *(junos)* read more unit-level interface statements

### Other

- Merge pull request #243 from asterust/feat/junos-interfaces-family-statements

## [0.5.12](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.11...asterust-junos-v0.5.12) - 2026-12-01

### Added

- *(junos)* read the DHCP client statements of a family
- *(junos)* read unit-level demux and advisory options
- *(junos)* read unit-level PPP and PPPoE options
- *(junos)* read ppp-options, radius-options, forwarding-class-accounting and targeted-options
- *(junos)* read services interface options
- *(junos)* read interface-range, interface-set and the global interfaces blocks
- *(junos)* read more interface-level statements
- *(junos)* read more Ethernet and LAG interface options

### Other

- Merge pull request #230 from asterust/release-plz-2026-12-01T02-21-54Z

## [0.5.11](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.10...asterust-junos-v0.5.11) - 2026-12-01

### Added

- *(junos)* read the last unmatched system statements
- *(junos)* read the system subscriber and DHCP server services
- *(junos)* read the system dhcp-local-server statements
- *(junos)* read the remaining small system statements

## [0.5.10](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.9...asterust-junos-v0.5.10) - 2026-12-01

### Added

- *(junos)* complete system arp, ntp, license, ssh, netconf and syslog options

### Other

- Merge pull request #227 from asterust/feat/junos-system-ntp-ssh-syslog

## [0.5.9](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.8...asterust-junos-v0.5.9) - 2026-11-30

### Added

- *(junos)* read system ddos-protection, access-line, packet-forwarding-options and fib-streaming
- *(junos)* read system configuration database, monitoring and snapshot options
- *(junos)* read more system services
- *(junos)* read system processes, scripts, extensions and commit options
- *(junos)* read system arp, icmp, tracing, proxy and authentication options

## [0.5.8](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.7...asterust-junos-v0.5.8) - 2026-11-30

### Added

- *(junos)* parse mc-ae, IRB gateway statements, nd6 options and mdi settings

### Other

- Merge pull request #219 from asterust/feat/junos-datacenter-interface-statements

## [0.5.7](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.6...asterust-junos-v0.5.7) - 2026-11-30

### Added

- *(junos)* parse interface esi and family ethernet-switching

### Other

- Merge pull request #217 from asterust/feat/junos-ethernet-switching
- Merge branch 'main' into feat/junos-ethernet-switching

## [0.5.6](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.5...asterust-junos-v0.5.6) - 2026-11-30

### Added

- *(junos)* parse three-color and hierarchical policers and more policer options
- *(junos)* parse simple and service filters, prefix actions and more filter actions

### Other

- Merge pull request #214 from asterust/feat/junos-firewall-gaps

## [0.5.5](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.4...asterust-junos-v0.5.5) - 2026-11-30

### Added

- *(junos)* parse interface tunnels, UDP ports, BFD damping and vlan-tags inner-list

### Other

- Merge pull request #212 from asterust/feat/junos-interface-units

## [0.5.4](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.3...asterust-junos-v0.5.4) - 2026-11-30

### Added

- *(junos)* parse the remaining optics-options and otn-options statements

### Other

- Merge pull request #210 from asterust/feat/junos-interfaces-gaps

## [0.5.3](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.2...asterust-junos-v0.5.3) - 2026-11-30

### Other

- Merge branch 'main' into chore/crate-keywords
- add keywords and categories to the crates and the wheel

## [0.5.2](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.1...asterust-junos-v0.5.2) - 2026-11-30

### Other

- *(junos)* update the crate description

## [0.5.1](https://github.com/asterust/asterust/compare/asterust-junos-v0.5.0...asterust-junos-v0.5.1) - 2026-11-30

### Added

- *(junos)* parse more policy-options definitions

### Other

- Merge pull request #202 from asterust/feat/junos-policy-definitions

## [0.5.0](https://github.com/asterust/asterust/compare/asterust-junos-v0.4.5...asterust-junos-v0.5.0) - 2026-11-30

### Other

- Merge pull request #200 from asterust/refactor/junos-twamp-evolved-hierarchy
- *(junos)* [**breaking**] move the Junos OS Evolved TWAMP statements to services monitoring

## [0.4.5](https://github.com/asterust/asterust/compare/asterust-junos-v0.4.4...asterust-junos-v0.4.5) - 2026-11-30

### Added

- *(junos)* parse more policy-statement then actions
- *(junos)* parse policy-statement validation-database

### Other

- Merge pull request #198 from asterust/feat/junos-policy-actions
- Merge pull request #197 from asterust/feat/junos-policy-validation

## [0.4.4](https://github.com/asterust/asterust/compare/asterust-junos-v0.4.3...asterust-junos-v0.4.4) - 2026-11-30

### Added

- *(junos)* parse services rpm twamp
- *(junos)* parse more policy-statement from and to conditions

### Other

- Merge branch 'main' into feat/junos-policy-conditions
- Merge pull request #195 from asterust/feat/junos-twamp

## [0.4.3](https://github.com/asterust/asterust/compare/asterust-junos-v0.4.2...asterust-junos-v0.4.3) - 2026-11-30

### Added

- *(junos)* parse protocols lldp-med

### Other

- *(junos)* move the module and source lists out of the README

## [0.4.2](https://github.com/asterust/asterust/compare/asterust-junos-v0.4.1...asterust-junos-v0.4.2) - 2026-11-30

### Added

- *(junos)* read dedicated buffers and ground the QFX class-of-service tests in the guide
- *(junos)* parse the platform class-of-service statements
- *(junos)* parse the remaining common class-of-service statements

### Other

- *(junos)* ground the congestion notification output queues in the QFX guide
- Merge main into feat/junos-class-of-service-platform
- Merge pull request #186 from asterust/feat/junos-class-of-service-remaining

## [0.4.1](https://github.com/asterust/asterust/compare/asterust-junos-v0.4.0...asterust-junos-v0.4.1) - 2026-11-30

### Added

- *(junos)* parse class-of-service interfaces, interface sets and traffic-control profiles
- *(junos)* add class_of_service to JunosDevice

### Other

- Merge pull request #183 from asterust/feat/junos-device-class-of-service

## [0.4.0](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.17...asterust-junos-v0.4.0) - 2026-11-30

### Added

- *(junos)* parse class-of-service definitions

### Other

- Merge pull request #181 from asterust/refactor/junos-device-fields
- Merge pull request #180 from asterust/feat/junos-class-of-service
- *(junos)* [**breaking**] expose the Junos views as fields of JunosDevice

## [0.3.17](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.16...asterust-junos-v0.3.17) - 2026-11-30

### Added

- *(junos)* parse protocols pcep

## [0.3.16](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.15...asterust-junos-v0.3.16) - 2026-11-29

### Added

- *(junos)* ground mpls router-wide fixtures in the MPLS guide and read auto-bandwidth blocks
- *(junos)* parse router-wide mpls traceoptions, statistics, diffserv-te and defaults

### Other

- Merge pull request #160 from asterust/release-plz-2026-11-29T23-11-13Z

## [0.3.15](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.14...asterust-junos-v0.3.15) - 2026-11-29

### Added

- *(junos)* parse protocols ospf3 with realms and inter-area prefix policies

## [0.3.14](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.13...asterust-junos-v0.3.14) - 2026-11-29

### Added

- *(junos)* parse protocols l2vpn in routing instances
- *(junos)* parse protocols evpn
- *(junos)* parse protocols lldp
- *(junos)* parse protocols igmp and mld

### Other

- Merge pull request #156 from asterust/feat/junos-l2vpn
- Merge branch 'main' into feat/junos-evpn
- Merge origin/main into feat/junos-lldp
- Merge origin/main into feat/junos-evpn
- Merge pull request #149 from asterust/feat/junos-igmp

## [0.3.13](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.12...asterust-junos-v0.3.13) - 2026-11-29

### Added

- *(junos)* parse protocols pim options, interfaces and rendezvous points

## [0.3.12](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.11...asterust-junos-v0.3.12) - 2026-11-29

### Added

- *(junos)* read system and interface secrets with the secrets feature

## [0.3.11](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.10...asterust-junos-v0.3.11) - 2026-11-29

### Other

- updated the following local packages: asterust

## [0.3.10](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.9...asterust-junos-v0.3.10) - 2026-11-29

### Added

- *(junos)* parse protocols ldp options, interfaces and sessions

## [0.3.9](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.8...asterust-junos-v0.3.9) - 2026-11-26

### Added

- *(junos)* add routing-options ribs, rib-groups, auto-export and fate-sharing
- *(junos)* add routing-options aggregate, generate and martians
- *(junos)* add routing-options static routes
- *(junos)* add routing-options global settings

### Other

- Merge pull request #90 from asterust/feat/junos-routing-options-ribs
- Merge pull request #89 from asterust/feat/junos-routing-options-aggregate
- Merge pull request #88 from asterust/feat/junos-routing-options-static
- Merge pull request #87 from asterust/feat/junos-routing-options-global

## [0.3.8](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.7...asterust-junos-v0.3.8) - 2026-11-26

### Other

- updated the following local packages: asterust

## [0.3.7](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.6...asterust-junos-v0.3.7) - 2026-11-26

### Other

- *(junos)* open module docs with the statement name and config path
- Merge origin/main into docs/junos-cli-reference-links
- *(junos)* link each module to its CLI Reference pages and follow rustdoc conventions

## [0.3.6](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.5...asterust-junos-v0.3.6) - 2026-11-26

### Added

- *(junos)* add interfaces optics-options, otn-options and link-degrade-monitor

### Fixed

- *(junos)* remove unused import in interfaces optics-options

### Other

- Merge pull request #80 from asterust/feat/junos-interfaces-optics-diagnostics
- Merge origin/main into feat/junos-interfaces-optics-diagnostics

## [0.3.5](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.4...asterust-junos-v0.3.5) - 2026-11-26

### Added

- *(junos)* add interfaces unit vlan-tags, vlan maps, encapsulation and auto-configure

### Other

- Merge pull request #78 from asterust/feat/junos-interfaces-vlan-units
- Merge origin/main into feat/junos-interfaces-vlan-units

## [0.3.4](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.3...asterust-junos-v0.3.4) - 2026-11-26

### Added

- *(junos)* add interfaces vrrp-group and aggregated-ether-options bfd-liveness-detection

### Other

- Merge pull request #76 from asterust/feat/junos-interfaces-vrrp-bfd
- Merge origin/main into feat/junos-interfaces-vrrp-bfd

## [0.3.3](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.2...asterust-junos-v0.3.3) - 2026-11-26

### Added

- *(junos)* add interfaces unit family filter, rpf-check, policer, sampling and address options

### Other

- Merge pull request #74 from asterust/feat/junos-interfaces-unit-family
- Merge origin/main into feat/junos-interfaces-unit-family

## [0.3.2](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.1...asterust-junos-v0.3.2) - 2026-11-26

### Added

- *(junos)* add interfaces ether-options and aggregated-ether-options

### Other

- Merge pull request #72 from asterust/feat/junos-interfaces-ethernet-lag
- Merge origin/main into feat/junos-interfaces-ethernet-lag

## [0.3.1](https://github.com/asterust/asterust/compare/asterust-junos-v0.3.0...asterust-junos-v0.3.1) - 2026-11-26

### Added

- *(junos)* add interfaces mtu, speed, encapsulation, vlan-tagging and other physical settings

### Other

- Merge pull request #70 from asterust/feat/junos-interfaces-physical-basics

## [0.3.0](https://github.com/asterust/asterust/compare/asterust-junos-v0.2.4...asterust-junos-v0.3.0) - 2026-11-26

### Other

- Merge pull request #68 from asterust/refactor/junos-mirror-config-layout
- Merge origin/main into refactor/junos-mirror-config-layout
- *(junos)* [**breaking**] mirror the config hierarchy in the module tree

## [0.2.4](https://github.com/asterust/asterust/compare/asterust-junos-v0.2.3...asterust-junos-v0.2.4) - 2026-11-26

### Added

- *(junos)* add system extensions, autoinstallation, schema and other niche settings

### Other

- Merge pull request #66 from asterust/feat/junos-system-niche-settings

## [0.2.3](https://github.com/asterust/asterust/compare/asterust-junos-v0.2.2...asterust-junos-v0.2.3) - 2026-11-26

### Added

- *(junos)* add system subscriber-management, static-subscribers and dhcp-local-server

### Other

- Merge remote-tracking branch 'origin/main' into feat/junos-system-subscriber-settings

## [0.2.2](https://github.com/asterust/asterust/compare/asterust-junos-v0.2.1...asterust-junos-v0.2.2) - 2026-11-26

### Added

- *(junos)* add system services web-management, netconf and xnm details
- *(junos)* add system commit, processes, scripts and flags

### Other

- Merge pull request #61 from asterust/feat/junos-system-services-details
- Merge pull request #60 from asterust/feat/junos-system-commit-processes-scripts

## [0.2.1](https://github.com/asterust/asterust/compare/asterust-junos-v0.2.0...asterust-junos-v0.2.1) - 2026-11-26

### Added

- *(junos)* add more system login, syslog and ssh options

### Other

- Merge pull request #58 from asterust/feat/junos-system-login-syslog-ssh-options

## [0.2.0](https://github.com/asterust/asterust/compare/asterust-junos-v0.1.5...asterust-junos-v0.2.0) - 2026-11-26

### Added

- *(junos)* add system archival and accounting

### Other

- Merge pull request #54 from asterust/refactor/junos-system-location-ports
- *(junos)* [**breaking**] model system location and ports as in the config

## [0.1.5](https://github.com/asterust/asterust/compare/asterust-junos-v0.1.4...asterust-junos-v0.1.5) - 2026-11-26

### Added

- *(junos)* add system internet-options and default-address-selection

### Other

- Merge pull request #53 from asterust/feat/junos-system-internet-options
- Merge pull request #52 from asterust/refactor/junos-system-modules
- *(junos)* split system into submodules

## [0.1.4](https://github.com/asterust/asterust/compare/asterust-junos-v0.1.3...asterust-junos-v0.1.4) - 2026-11-26

### Added

- *(junos)* add system location, ports and configuration limits
- *(junos)* add system authentication-order, radius-server and tacplus-server
- *(junos)* add system name resolution and backup-router settings

## [0.1.3](https://github.com/asterust/asterust/compare/asterust-junos-v0.1.2...asterust-junos-v0.1.3) - 2026-11-26

### Added

- *(junos)* add system services outbound-ssh
- *(junos)* add system syslog archive
- *(junos)* add system root-authentication
- *(junos)* add system time-zone
- *(junos)* add system domain-name

### Other

- Merge pull request #47 from asterust/feat/junos-system-outbound-ssh
- Merge pull request #46 from asterust/feat/junos-system-syslog-archive
- Merge pull request #44 from asterust/feat/junos-system-root-authentication
- Merge pull request #43 from asterust/feat/junos-system-time-zone
- Merge pull request #42 from asterust/feat/junos-system-domain-name

## [0.1.2](https://github.com/asterust/asterust/compare/asterust-junos-v0.1.1...asterust-junos-v0.1.2) - 2026-11-26

### Added

- *(junos)* add system services
- *(junos)* add system login

### Other

- Merge pull request #41 from asterust/feat/junos-system-services
- Merge pull request #39 from asterust/feat/junos-system-login

## [0.1.1](https://github.com/asterust/asterust/compare/asterust-junos-v0.1.0...asterust-junos-v0.1.1) - 2026-11-26

### Added

- *(junos)* add system syslog
- *(junos)* add system ntp
- *(junos)* add system name-servers
- *(junos)* add system view with host-name

## [0.1.0](https://github.com/asterust/asterust/releases/tag/asterust-junos-v0.1.0) - 2026-11-26

### Added

- add asterust-junos crate with typed JunOS views

### Other

- *(junos)* ground the BGP/interface/OSPF fixtures in Juniper's BGP guide
