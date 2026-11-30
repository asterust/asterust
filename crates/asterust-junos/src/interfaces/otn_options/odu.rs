//! `odu-delay-management` and `preemptive-fast-reroute`
//! `interfaces <name> { otn-options { odu-delay-management { ... } preemptive-fast-reroute { ... } } }`.
//!
//! # See also
//!
//! - [odu-delay-management](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/odu-delay-management-edit-interfaces-otn-options.html)
//! - [preemptive-fast-reroute](https://networkingdocs.hpe.com/documentation/us/en/software/junos/cli-reference/topics/ref/statement/preemptive-fast-reroute-edit-interfaces-otn-options-qfx-series.html)

use crate::{arg_of, toggle};
use asterust::config::ConfigLine;

/// The `odu-delay-management` settings of an OTN interface.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct OduDelayManagement {
    /// `Some(true)` for `bypass`, `Some(false)` for `no-bypass`.
    pub bypass: Option<bool>,
    /// `Some(true)` for `monitor-end-point`, `Some(false)` for `no-monitor-end-point`.
    pub monitor_end_point: Option<bool>,
    pub number_of_frames: Option<String>,
    /// `Some(true)` for `start-measurement`, `Some(false)` for `no-start-measurement`.
    pub start_measurement: Option<bool>,
    /// `Some(true)` for `remoteloopenable`, `Some(false)` for `no-remoteloopenable`.
    pub remote_loop_enable: Option<bool>,
}

/// The `preemptive-fast-reroute` settings of an OTN interface; each is `Some(true)` when enabled and `Some(false)`
/// when written with the `no-` prefix.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PreemptiveFastReroute {
    pub backward_frr_enable: Option<bool>,
    pub signal_degrade_monitor_enable: Option<bool>,
    pub odu_backward_frr_enable: Option<bool>,
    pub odu_signal_degrade_monitor_enable: Option<bool>,
}

pub(super) fn parse_odu_delay_management(line: &ConfigLine) -> OduDelayManagement {
    OduDelayManagement {
        bypass: toggle(line, "bypass"),
        monitor_end_point: toggle(line, "monitor-end-point"),
        number_of_frames: arg_of(line, "number-of-frames").map(str::to_string),
        start_measurement: toggle(line, "start-measurement"),
        remote_loop_enable: toggle(line, "remoteloopenable"),
    }
}

pub(super) fn parse_preemptive_fast_reroute(line: &ConfigLine) -> PreemptiveFastReroute {
    PreemptiveFastReroute {
        backward_frr_enable: toggle(line, "backward-frr-enable"),
        signal_degrade_monitor_enable: toggle(line, "signal-degrade-monitor-enable"),
        odu_backward_frr_enable: toggle(line, "odu-backward-frr-enable"),
        odu_signal_degrade_monitor_enable: toggle(line, "odu-signal-degrade-monitor-enable"),
    }
}
