//! `scssdk_eut2.h` (SDK SCS 1.17).
//!
//! (@brief) ETS 2 specific constants.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]

use std::ffi::CStr;
use crate::scssdk::*;


/**
 * (@brief) Value used in the scs_sdk_init_params_t::game_id to identify this game.
 */
pub const SCS_GAME_ID_EUT2: &CStr = c"eut2";
