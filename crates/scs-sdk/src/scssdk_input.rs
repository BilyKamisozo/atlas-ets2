//! `scssdk_input.h` (SDK SCS 1.17).
//!
//! (@brief) Input SDK.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use crate::scssdk::*;
use crate::scssdk_value::*;
use crate::scssdk_input_device::*;


/**
 * (@name) Versions of the input SDK
 *
 * Changes in the major version indicate incompatible changes in the API.
 * Changes in the minor version indicate additions.
 */
//@{
pub const SCS_INPUT_VERSION_1_00: scs_u32_t = SCS_MAKE_VERSION(1, 0);
pub const SCS_INPUT_VERSION_CURRENT: scs_u32_t = SCS_INPUT_VERSION_1_00;
//@}

// Structures used to pass additional data to the initialization function.

/**
 * (@brief) Common ancestor to all structures providing parameters to the input
 * initialization.
 */
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scs_input_init_params_t {
    method_indicating_this_is_not_a_c_struct: [u8; 0]
}

/**
 * (@brief) Initialization parameters for the 1.00 version of the input API.
 */
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scs_input_init_params_v100_t {
    /**
     * (@brief) Common initialization parameters.
     */
    pub common: scs_sdk_init_params_v100_t,

    /**
     * (@name) Function used to register input device.
     */
    pub register_device: scs_input_register_device_t
}
scs_check_size!(scs_input_init_params_v100_t, 20, 40);

// Functions which should be exported by the dynamic library serving as
// recipient of the input.

/**
 * (@brief) Initializes input support.
 *
 * This function must be provided by the library if it wants to support input API.
 *
 * The engine will call this function with API versions it supports starting from the latest
 * until the function returns SCS_RESULT_ok or error other than SCS_RESULT_unsupported or it
 * runs out of supported versions.
 *
 * (@param version) Version of the API to initialize.
 * (@param params) Structure with additional initialization data specific to the specified API version.
 * (@return) SCS_RESULT_ok if version is supported and library was initialized. Error code otherwise.
 */
#[unsafe(no_mangle)]
pub extern "system" fn scs_input_init(version: scs_u32_t, params: *const scs_input_init_params_t)  {}

/**
 * (@brief) Shuts down the input support.
 *
 * The engine will call this function if available and if the scs_input_init indicated
 * success.
 */
pub extern "system" fn scs_input_shutdown() {}
