# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.10](https://github.com/asterust/asterust/compare/asterust-v0.2.9...asterust-v0.2.10) - 2026-11-30

### Other

- Merge branch 'main' into chore/crate-keywords
- add keywords and categories to the crates and the wheel

## [0.2.9](https://github.com/asterust/asterust/compare/asterust-v0.2.8...asterust-v0.2.9) - 2026-11-30

### Other

- *(junos)* update the crate description
- Merge pull request #205 from asterust/docs/readme-junos-row
- Merge pull request #204 from asterust/docs/readme-why
- update the asterust-junos row of the package table
- explain why asterust reads the configuration as written

## [0.2.8](https://github.com/asterust/asterust/compare/asterust-v0.2.7...asterust-v0.2.8) - 2026-11-29

### Added

- *(junos)* read system and interface secrets with the secrets feature
- *(junos)* read protocol secrets with the secrets feature

### Other

- Merge pull request #142 from asterust/feat/junos-secrets-protocols

## [0.2.7](https://github.com/asterust/asterust/compare/asterust-v0.2.6...asterust-v0.2.7) - 2026-11-29

### Fixed

- *(config)* drop the trailing ## comment after a juniper statement

### Other

- Merge pull request #141 from asterust/fix/juniper-trailing-comment

## [0.2.6](https://github.com/asterust/asterust/compare/asterust-v0.2.5...asterust-v0.2.6) - 2026-11-27

### Added

- *(junos)* parse policy actions load-balance, resolution-map, multipath-resolve and srv6
- *(junos)* parse protocols source-packet-routing segment lists and source-routing-paths

### Other

- Merge pull request #110 from asterust/docs/junos-cli-reference-links
- add rustdoc style and CLI Reference link guidance to AGENTS.md

## [0.2.5](https://github.com/asterust/asterust/compare/asterust-v0.2.4...asterust-v0.2.5) - 2026-11-26

### Other

- fill in and modernize rustdoc for the core asterust crate

## [0.2.4](https://github.com/asterust/asterust/compare/asterust-v0.2.3...asterust-v0.2.4) - 2026-11-26

### Added

- add asterust-junos crate with typed JunOS views

### Other

- Merge pull request #29 from asterust/release-plz-2026-11-26T08-26-51Z
- *(junos)* ground the BGP/interface/OSPF fixtures in Juniper's BGP guide

## [0.2.3](https://github.com/asterust/asterust/compare/asterust-v0.2.2...asterust-v0.2.3) - 2026-11-26

### Other

- Merge pull request #27 from asterust/docs/readme-workspace
- update README for the workspace, platform crates and Python package

## [0.2.2](https://github.com/asterust/asterust/compare/asterust-v0.2.1...asterust-v0.2.2) - 2026-11-26

### Other

- use the default asterust-py-v tag and release names for the Python package
- name the asterust-py GitHub Release after its py-v tag

## [0.2.1](https://github.com/asterust/asterust/compare/asterust-v0.2.0...asterust-v0.2.1) - 2026-11-26

### Added

- add ConfigLine keyword helpers and device traits
- add asterust.iosxe Python module
- add asterust-iosxe crate with typed IOS XE blocks
- add asterust-py PyO3 bindings (config tree + IosXrDevice)
- add asterust-iosxr workspace crate with typed IOS XR blocks

### Other

- automate per-crate releases with release-plz
- publish wheels and sdist to PyPI on py-v* tags
- shorten IosXrDevice getters to interfaces/ospf/bgp/isis
