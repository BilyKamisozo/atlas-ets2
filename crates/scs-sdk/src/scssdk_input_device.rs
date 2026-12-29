//! `scssdk_input_device.h` (SDK SCS 1.17).
//!
//! (@brief) Input SDK - devices.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use crate::scssdk::*;
use crate::scssdk_value::*;
use crate::scssdk_input_event::*;


/**
 * (@name) Types of input devices.
 */
//@{

pub type scs_input_device_type_t = scs_u32_t;
pub const SCS_INPUT_DEVICE_TYPE_INVALID: scs_input_device_type_t = 0;

/**
 * (@brief) Generic device bindable in the game UI.
 */
pub const SCS_INPUT_DEVICE_TYPE_generic: scs_input_device_type_t = 1;

/**
 * (@brief) Semantical device.
 *
 * The inputs of this device map directly to mixes with the same
 * name the same way the Steam Input works. No binding UI is
 * supported. This allows the device to work without user having
 * to do any configuration however it also means that if the
 * game mixes change, the user will be unable to adjust the binding
 * and a plugin update will be required.
 *
 * Note that only subset of mixes are supported. If mix expression
 * in a fresh controls.sii references something like "semantical.<mixname>?0",
 * then semantical input is likely supported for that mix.
 */
pub const SCS_INPUT_DEVICE_TYPE_semantical: scs_input_device_type_t = 2;

//@}

/**
 * (@brief) Maximal number of inputs allowed on a single device.
 */
pub const SCS_INPUT_MAX_INPUT_COUNT: scs_u32_t = 400;

/**
 * (@brief) Information about a single input of the input device.
 */
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_input_device_input_t {
    /**
     * (@brief) Name of this input used in the configuration file
     *
     * This string can contain only the following characters:
     * @li lower-cased english letters
     * @li digits
     * @li underscore
     */
    pub name: scs_string_t,

    /**
     * (@brief) Name of the input shown to the user.
     *
     * Currently only the following characters are allowed:
     * @li English letters
     * @li digits
     * @li underscore
     * @li space
     * @li dot
     */
    pub display_name: scs_string_t,

    /**
     * (@brief) Type of the value provided by this input.
     *
     * Only the following value types are supported:
     * @li SCS_VALUE_TYPE_bool
     * @li SCS_VALUE_TYPE_float
     */
    pub value_type: scs_value_type_t,

    /**
     * (@brief) Explicit 8-byte alignment for structure size.
     */
    #[cfg(target_pointer_width = "64")]
    pub _padding: scs_u32_t
}
scs_check_size!(scs_input_device_input_t, 12, 24);

/**
 * (@brief) Type of function called to notify about changes in device activity state
 *
 * (@param active) Nonzero if the device is active and processing events.
 * (@param context) Context information passed during device registration.
 */
pub type scs_input_active_callback_t = unsafe extern "system" fn (active: scs_u8_t, context: scs_context_t);

/**
 * (@brief) Input device.
 */
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_input_device_t {
    /**
     * (@brief) Name of this device used in the configuration file
     *
     * Must be unique among all input plugins.
     *
     * This string can contain only the following characters:
     * @li lower-cased English letters
     * @li digits
     * @li underscore
     */
    pub name: scs_string_t,

    /**
     * (@brief) Name of the device shown to the user.
     *
     * Currently only the following characters are allowed:
     * @li English letters
     * @li digits
     * @li underscore
     * @li space
     * @li dot
     */
    pub display_name: scs_string_t,

    /**
     * (@brief) Type of this device.
     */
    pub type_: scs_input_device_type_t,

    /**
     * (@brief) Number of inputs in the inputs array.
     *
     * There must be at least one input.
     */
    pub input_count: scs_u32_t,

    /**
     * (@brief) Individual inputs.
     */
    pub input: *const scs_input_device_input_t,

    /**
     * (@brief) Context value to provide to the callbacks.
     */
    pub callback_context: scs_context_t,

    /**
     * (@brief) Callback called when device activity state changes
     *
     * Optional
     */
    pub input_active_callback: scs_input_active_callback_t,

    /**
     * (@brief) Callback to call to retrieve input events.
     *
     * Only called when the device is active.
     *
     * Required
     */
    pub input_event_callback: scs_input_event_callback_t
}
scs_check_size!(scs_input_device_t, 32, 56);

/**
 * (@brief) Registers a input device
 *
 * This function can be only called from scs_input_init. Devices are automatically unregistered before
 * calling scs_input_shutdown.
 *
 * (@param device_info) Information about the device. The structure is fully processed during the call.
 * (@return) SCS_RESULT_ok on successful registration. Error code otherwise.
 */
pub type scs_input_register_device_t = unsafe extern "system" fn (device_info: *const scs_input_device_t);
