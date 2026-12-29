//! `scssdk_telemetry_trailer_common_channels.h` (SDK SCS 1.17).
//!
//! (@brief) Trailer telemetry specific constants for channels.
//!
//! See scssdk_telemetry_truck_common_channels.h for more info.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use std::ffi::CStr;
use crate::scssdk::*;


/**
 * Telemetry SDK supports multiple trailers.
 *
 * To get information about more trailers replace "trailer." with "trailer.[index].".
 * Connected state for trailers would be:
 *
 * First trailer: "trailer.0.connected"
 * Second trailer: "trailer.1.connected"
 * ...
 * Six-th trailer: "trailer.5.connected"
 * etc
 *
 * Maximum number of trailers that can be reported by telemetry SDK
 * is defined by @c SCS_TELEMETRY_trailers_count.
 */

/**
 * (@brief) Is the trailer connected to the truck?
 *
 * Type: bool
 */
pub const SCS_TELEMETRY_TRAILER_CHANNEL_connected: &CStr = c"trailer.connected";

/**
 * (@brief) How much is the cargo damaged that is loaded to this trailer in <0.0, 1.0> range.
 *
 * Type: float
 */
pub const SCS_TELEMETRY_TRAILER_CHANNEL_cargo_damage: &CStr = c"trailer.cargo.damage";

/**
 * (@name) Channels similar to the truck ones
 *
 * See scssdk_telemetry_truck_common_channels.h for description of
 * corresponding truck channels
 */
//@{
pub const SCS_TELEMETRY_TRAILER_CHANNEL_world_placement: &CStr = c"trailer.world.placement";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_local_linear_velocity: &CStr = c"trailer.velocity.linear";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_local_angular_velocity: &CStr = c"trailer.velocity.angular";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_local_linear_acceleration: &CStr = c"trailer.acceleration.linear";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_local_angular_acceleration: &CStr = c"trailer.acceleration.angular";

// Damage.

pub const SCS_TELEMETRY_TRAILER_CHANNEL_wear_body: &CStr = c"trailer.wear.body";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wear_chassis: &CStr = c"trailer.wear.chassis";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wear_wheels: &CStr = c"trailer.wear.wheels";

// Wheels.

pub const SCS_TELEMETRY_TRAILER_CHANNEL_wheel_susp_deflection: &CStr = c"trailer.wheel.suspension.deflection";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wheel_on_ground: &CStr = c"trailer.wheel.on_ground";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wheel_substance: &CStr = c"trailer.wheel.substance";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wheel_velocity: &CStr = c"trailer.wheel.angular_velocity";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wheel_steering: &CStr = c"trailer.wheel.steering";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wheel_rotation: &CStr = c"trailer.wheel.rotation";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wheel_lift: &CStr = c"trailer.wheel.lift";
pub const SCS_TELEMETRY_TRAILER_CHANNEL_wheel_lift_offset: &CStr = c"trailer.wheel.lift.offset";
//@}
