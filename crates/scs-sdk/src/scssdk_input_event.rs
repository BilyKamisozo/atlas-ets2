//! `scssdk_input_event.h` (SDK SCS 1.17).
//!
//! (@brief) Input SDK - events.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use crate::scssdk::*;
use crate::scssdk_value::*;


/**
 * (@brief) Information about a input event.
 */
#[repr(C)]
#[derive(Clone, Copy)]
pub struct scs_input_event_t {
    /**
     * (@brief) Zero-based index of input this event is for.
     */
    pub input_index: scs_u32_t,

    /**
     * @brief The event value.
     *
     * Must use the value type corresponding to the value_type the input was registered with.
     */
    pub union: scs_input_event_union_t
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union scs_input_event_union_t {
    pub value_bool: scs_value_bool_t,
    pub value_float: scs_value_float_t,
    pub _sizing_for_future_extensions: [f32; 6]
}
scs_check_size!(scs_input_event_t, 28, 28);

/**
 * (@brief) Indicates that this is the first call of this callback for the current device in the current frame.
 */
pub const SCS_INPUT_EVENT_CALLBACK_FLAG_first_in_frame: scs_u32_t = 0x00000001;

/**
 * (@brief) Indicates that this is the first call of this callback after device became active.
 *
 * When this flag is set, the first_in_frame flag will be set as well.
 */
pub const SCS_INPUT_EVENT_CALLBACK_FLAG_first_after_activation: scs_u32_t = 0x00000002;

/**
 * (@brief Type of function called to retrieve next event from the input device
 *
 * This function is called on the main thread and must be quick. In each frame where the
 * device is active, this function will be called repeatedly until it returns SCS_RESULT_not_found.
 *
 * (@param[out] event_info) Store the event info here. Ignored if the function returns anything other than SCS_RESULT_ok.
 * (@param flags) Combination of relevant SCS_INPUT_EVENT_CALLBACK_FLAG_* flags.
 * (@param context) Context information passed during device registration.
 * (@return) SCS_RESULT_ok when event was retrieved, SCS_RESULT_not_found when there was no event. Any other value
 *         will disconnect the device and prevent future related callbacks.
 */
pub type scs_input_event_callback_t = unsafe extern "system" fn (event_info: *const scs_input_event_t, flags: scs_u32_t, context: scs_context_t);
