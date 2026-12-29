//! `scssdk_input_eut2.h` (SDK SCS 1.17).
//!
//! (@brief) ETS2 input specific constants.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use crate::scssdk::*;


/**
 * (@name) Value used in the scs_sdk_init_params_t::game_version
 *
 * Changes in the major version indicate incompatible changes.
 * Changes in the minor version indicate compatible changes (e.g. added more types)
 *
 * Changes:
 * 1.00 - initial version
 */
//@{
pub const SCS_INPUT_EUT2_GAME_VERSION_1_00: scs_u32_t = SCS_MAKE_VERSION(1, 0);
pub const SCS_INPUT_EUT2_GAME_VERSION_CURRENT: scs_u32_t = SCS_INPUT_EUT2_GAME_VERSION_1_00;
//@}
