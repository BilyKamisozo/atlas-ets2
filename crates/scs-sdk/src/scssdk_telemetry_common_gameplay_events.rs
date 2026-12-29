//! `scssdk_telemetry_common_gameplay_events.h` (SDK SCS 1.17).
//!
//! (@brief) Telemetry specific gameplay events which might be used by more than one game.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use std::ffi::CStr;
use crate::scssdk::*;


/**
 * (@brief) Event called when job is cancelled.
 *
 * Attributes:
 * @li cancel_penalty
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_job_cancelled: &CStr = c"job.cancelled";

/**
 * (@brief) Event called when car job is cancelled.
 *
 * Attributes:
 * @li cancel_penalty
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_car_job_cancelled: &CStr = c"car_job.cancelled";

/**
 * (@brief) Event called when bus job is cancelled.
 *
 * Attributes:
 * @li cancel_penalty
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_bus_job_cancelled: &CStr = c"bus_job.cancelled";

/**
 * (@brief) Event called when job is delivered.
 *
 * Attributes:
 * @li revenue
 * @li earned_xp
 * @li cargo_damage
 * @li distance_km
 * @li delivery_time
 * @li autopark_used
 * @li autoload_used
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_job_delivered: &CStr = c"job.delivered";

/**
 * (@brief) Event called when car job is delivered.
 *
 * Attributes:
 * @li revenue
 * @li earned_xp
 * @li cargo_damage
 * @li vehicle_damage
 * @li distance_km
 * @li delivery_time
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_car_job_delivered: &CStr = c"car_job.delivered";

/**
 * (@brief) Event called when bus job is completed.
 *
 * Attributes:
 * @li revenue
 * @li earned_xp
 * @li passenger_satisfaction
 * @li distance_km
 * @li delivery_time
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_bus_job_completed: &CStr = c"bus_job.completed";

/**
 * (@brief) Event called when player gets fined.
 *
 * Attributes:
 * @li fine_offence
 * @li fine_amount
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_player_fined: &CStr = c"player.fined";

/**
 * (@brief) Event called when player pays for a tollgate.
 *
 * Attributes:
 * @li pay_amount
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_player_tollgate_paid: &CStr = c"player.tollgate.paid";

/**
 * @brief Event called when player uses a ferry.
 *
 * Attributes:
 * @li pay_amount
 * @li source_name
 * @li target_name
 * @li source_id
 * @li target_id
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_player_use_ferry: &CStr = c"player.use.ferry";

/**
 * (@brief) Event called when player uses a train.
 *
 * Attributes:
 * @li pay_amount
 * @li source_name
 * @li target_name
 * @li source_id
 * @li target_id
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_player_use_train: &CStr = c"player.use.train";

// Attributes

/**
 * (@brief) The penalty for cancelling the job in native game currency. (Can be 0)
 *
 * Type: s64
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_cancel_penalty: &CStr = c"cancel.penalty";

/**
 * (@brief) The job revenue in native game currency.
 *
 * Type: s64
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_revenue: &CStr = c"revenue";

/**
 * (@brief) How much XP player received for the job.
 *
 * Type: s32
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_earned_xp: &CStr = c"earned.xp";

/**
 * (@brief) Total cargo damage. (Range <0.0, 1.0>)
 *
 * Type: float
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_cargo_damage: &CStr = c"cargo.damage";

/**
 * (@brief) Total vehicle damage. (Range <0.0, 1.0>)
 *
 * Type: float
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_vehicle_damage: &CStr = c"vehicle.damage";

/**
 * (@brief) The real distance in km on the job.
 *
 * Type: float
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_distance_km: &CStr = c"distance.km";

/**
 * (@brief) Total time spend on the job in game minutes.
 *
 * Type: u32
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_delivery_time: &CStr = c"delivery.time";

/**
 * (@brief) Was auto parking used on this job?
 *
 * Type: bool
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_auto_park_used: &CStr = c"auto.park.used";

/**
 * (@brief) Was auto loading used on this job? (always @c true for non cargo market jobs)
 *
 * Type: bool
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_auto_load_used: &CStr = c"auto.load.used";

/**
 * (@brief) Average total passenger satisfaction. (Range <0.0, 1.0>)
 *
 * Type: float
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_passenger_satisfaction: &CStr = c"passenger.satisfaction";

/**
 * (@brief) Fine offence type.
 *
 * Possible values:
 * @li crash
 * @li avoid_sleeping
 * @li wrong_way
 * @li speeding_camera
 * @li no_lights
 * @li red_signal
 * @li speeding
 * @li avoid_weighing
 * @li illegal_trailer
 * @li avoid_inspection
 * @li illegal_border_crossing
 * @li hard_shoulder_violation
 * @li damaged_vehicle_usage
 * @li generic
 *
 * Type: string
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_fine_offence: &CStr = c"fine.offence";

/**
 * (@brief) Fine offence amount in native game currency.
 *
 * Type: s64
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_fine_amount: &CStr = c"fine.amount";

/**
 * (@brief) How much player was charged for this action (in native game currency)
 *
 * Type: s64
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_pay_amount: &CStr = c"pay.amount";

/**
 * (@brief) The name of the transportation source.
 *
 * Type: string
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_source_name: &CStr = c"source.name";

/**
 * (@brief) The name of the transportation target.
 *
 * Type: string
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_target_name: &CStr = c"target.name";

/**
 * (@brief) The id of the transportation source.
 *
 * Type: string
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_source_id: &CStr = c"source.id";

/**
 * @brief The id of the transportation target.
 *
 * Type: string
 */
pub const SCS_TELEMETRY_GAMEPLAY_EVENT_ATTRIBUTE_target_id: &CStr = c"target.id";
