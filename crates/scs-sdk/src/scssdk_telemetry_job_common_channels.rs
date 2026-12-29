//! `scssdk_telemetry_job_common_channels.h` (SDK SCS 1.17).
//!
//! (@brief) Job telemetry specific constants for channels.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use std::ffi::CStr;
use crate::scssdk::*;


/**
 * (@brief) The total damage of the cargo in range 0.0 to 1.0.
 *
 * Type: float
 */
pub const SCS_TELEMETRY_JOB_CHANNEL_cargo_damage: &CStr = c"job.cargo.damage";

/**
 * (@brief) Current average satisfaction of passengers during bus job.
 *
 * Defined during bus job. Not provided if no bus job is active.
 *
 * Type: float
 */
pub const SCS_TELEMETRY_BUS_JOB_CHANNEL_average_satisfaction: &CStr = c"bus_job.average_satisfaction";
