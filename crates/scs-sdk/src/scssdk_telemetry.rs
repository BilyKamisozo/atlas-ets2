//! `scssdk_telemetry.h` (SDK SCS 1.17).
//!
//! (@brief) Telemetry SDK.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use crate::scssdk::*;
use crate::scssdk_value::*;
use crate::scssdk_telemetry_channel::*;
use crate::scssdk_telemetry_event::*;


/**
 * (@name) Versions of the telemetry SDK
 *
 * Changes in the major version indicate incompatible changes in the API.
 * Changes in the minor version indicate additions (e.g. more events, defined
 * types as long layout of existing fields in scs_value_t does not change).
 *
 * 1.01 version - added s64 type support, added gameplay events
 */
//@{
pub const SCS_TELEMETRY_VERSION_1_00: scs_u32_t = SCS_MAKE_VERSION(1, 0);
pub const SCS_TELEMETRY_VERSION_1_01: scs_u32_t = SCS_MAKE_VERSION(1, 1);
pub const SCS_TELEMETRY_VERSION_CURRENT: scs_u32_t = SCS_TELEMETRY_VERSION_1_01;
//@}

// Structures used to pass additional data to the initialization function.

/**
 * (@brief) Common ancestor to all structures providing parameters to the telemetry
 * initialization.
 */
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scs_telemetry_init_params_t {
    method_indicating_this_is_not_a_c_struct: [u8; 0]
}

/**
 * (@brief) Initialization parameters for the 1.00 version of the telemetry API.
 */
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scs_telemetry_init_params_v100_t {
    /**
     * (@brief) Common initialization parameters.
     */
    pub common: scs_sdk_init_params_v100_t,

    /**
     * (@name) Functions used to handle registration of event callbacks.
     */
    //@{
    pub register_for_event: scs_telemetry_register_for_event_t,
    pub unregister_from_event: scs_telemetry_unregister_from_event_t,
    //@}

    /**
     * (@name) Functions used to handle registration of telemetry callbacks.
     */
    //@{
    pub register_for_channel: scs_telemetry_register_for_channel_t,
    pub unregister_from_channel: scs_telemetry_unregister_from_channel_t
    //@}
}
scs_check_size!(scs_telemetry_init_params_v100_t, 32, 64);

/**
 * (@brief) Initialization parameters for the 1.01 version of the telemetry API.
 */
pub type scs_telemetry_init_params_v101_t = scs_telemetry_init_params_v100_t;

// Functions which should be exported by the dynamic library serving as
// recipient of the telemetry.

/**
 * (@brief) Initializes telemetry support.
 *
 * This function must be provided by the library if it wants to support telemetry API.
 *
 * The engine will call this function with API versions it supports starting from the latest
 * until the function returns SCS_RESULT_ok or error other than SCS_RESULT_unsupported or it
 * runs out of supported versions.
 *
 * At the time this function is called, the telemetry is in the paused state.
 *
 * (@param version) Version of the API to initialize.
 * (@param params) Structure with additional initialization data specific to the specified API version.
 * (@return) SCS_RESULT_ok if version is supported and library was initialized. Error code otherwise.
 */
#[unsafe(no_mangle)]
pub extern "system" fn scs_telemetry_init(version: scs_u32_t, params: *const scs_telemetry_init_params_t) {}

/**
 * (@brief) Shuts down the telemetry support.
 *
 * The engine will call this function if available and if the scs_telemetry_init indicated
 * success.
 */
#[unsafe(no_mangle)]
pub extern "system" fn scs_telemetry_shutdown() {}
