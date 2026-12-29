//! `scssdk.h` (SDK SCS 1.17).
//! 
//! (@brief) Common SDK types and structures.

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case)]


pub type scs_u8_t = u8;
pub type scs_u16_t = u16;
pub type scs_s32_t = i32;
pub type scs_u32_t = u32;
pub type scs_u64_t = u64;
pub type scs_s64_t = i64;
pub type scs_float_t = f32;
pub type scs_double_t = f64;
pub type scs_string_t = *const core::ffi::c_char;

// Architecture CPU
#[cfg(target_pointer_width = "64")]
pub const SCS_ARCHITECTURE_x64: bool = true;
#[cfg(target_pointer_width = "64")]
pub const SCS_CPU_BITNESS: u32 = 64;
#[cfg(target_pointer_width = "32")]
pub const SCS_ARCHITECTURE_x86: bool = true;
#[cfg(target_pointer_width = "32")]
pub const SCS_CPU_BITNESS: u32 = 32;

// Cible msvc (Windows)
#[cfg(target_env = "msvc")]
pub const SCS_PF_U64: &str = "I64u";
#[cfg(target_env = "msvc")]
pub const SCS_PF_S64: &str = "I64d";

// Cible GNU & autre (Linux)
#[cfg(all(not(target_env = "msvc"), target_pointer_width = "64"))]
pub const SCS_PF_U64: &str = "lu";
#[cfg(all(not(target_env = "msvc"), target_pointer_width = "64"))]
pub const SCS_PF_S64: &str = "ld";
#[cfg(all(not(target_env = "msvc"), target_pointer_width = "32"))]
pub const SCS_PF_U64: &str = "llu";
#[cfg(all(not(target_env = "msvc"), target_pointer_width = "32"))]
pub const SCS_PF_S64: &str = "lld";

// Valeur spéciale indiquant l’absence d’index valide (UINT32_MAX).
pub const SCS_U32_NIL: scs_u32_t = scs_u32_t::MAX; // const scs_u32_t SCS_U32_NIL = static_cast<scs_u32_t>(-1);

/**
 * (@brief) Type of value provided during callback registration and passed back
 * to the callback.
 */
pub type scs_context_t = *mut core::ffi::c_void;

/**
 * (@brief) Timestamp value.
 *
 * Value is expressed in microseconds.
 */
pub type scs_timestamp_t = scs_u64_t;

/// Common return code
pub type scs_result_t = scs_s32_t;
pub const SCS_RESULT_ok: scs_result_t = 0; // Operation succeeded.
pub const SCS_RESULT_unsupported: scs_result_t = -1; // Operation or specified parameters are not supported. (e.g. the plugin does not support the requested version of the API)
pub const SCS_RESULT_invalid_parameter: scs_result_t = -2;// Specified parameter is not valid (e.g. null value of callback, invalid combination of flags).
pub const SCS_RESULT_already_registered: scs_result_t = -3; // There is already a registered conflicting object (e.g. callback for the specified event/channel, input device with the same name).
pub const SCS_RESULT_not_found: scs_result_t = -4; // Specified item (e.g. channel) was not found.
pub const SCS_RESULT_unsupported_type: scs_result_t = -5; // Specified value type is not supported (e.g. channel does not provide that value type).
pub const SCS_RESULT_not_now: scs_result_t = -6; // Action (event/callback registration) is not allowed in the current state. Indicates incorrect use of the api.
pub const SCS_RESULT_generic_error: scs_result_t = -7; // Error not covered by other existing code.

// Function definition macros.
//#[macro_export]
//macro_rules! SCSAPI_RESULT { (($($arg:ty),* $(,)?)) => { unsafe extern "system" fn ($($arg),*) -> $crate::scs_result_t }; } // #define SCSAPI_RESULT   scs_result_t SCSAPIFUNC
//#[macro_export]
//macro_rules! SCSAPI_VOID { (($($arg:ty),* $(,)?)) => { unsafe extern "system" fn ($($arg),*) }; } // #define SCSAPI_VOID   void SCSAPIFUNC

//#[macro_export]
//macro_rules! SCSAPI_RESULT_FPTR { ($($arg:ty),* $(,)?) => { unsafe extern "system" fn($($arg),*) -> $crate::scs_result_t }; } // #define SCSAPI_RESULT_FPTR(function_name)   scs_result_t (SCSAPIFUNC *function_name)
//#[macro_export]
//macro_rules! SCSAPI_VOID_FPTR { ($($arg:ty),* $(,)?) => { unsafe extern "system" fn($($arg),*) }; } // #define SCSAPI_VOID_FPTR(function_name)  void (SCSAPIFUNC *function_name)

// Compile time checks.
#[cfg(target_pointer_width = "32")]
macro_rules! scs_check_size {
    ($structure:ty, $expected_32:expr, $expected_64:expr $(,)?) => { const _: () = assert!(core::mem::size_of::<$structure>() == $expected_32); };
}
#[cfg(target_pointer_width = "64")]
macro_rules! scs_check_size {
    ($structure:ty, $expected_32:expr, $expected_64:expr $(,)?) => { const _: () = assert!(core::mem::size_of::<$structure>() == $expected_64); };
}
pub(crate) use scs_check_size;

// Types of messages printed to log.
pub type scs_log_type_t = scs_s32_t;
pub const SCS_LOG_TYPE_message: scs_log_type_t = 0;
pub const SCS_LOG_TYPE_warning: scs_log_type_t = 1;
pub const SCS_LOG_TYPE_error: scs_log_type_t = 2;

// Version support.
pub const fn SCS_MAKE_VERSION(major: scs_u32_t, minor: scs_u32_t) -> scs_u32_t {(major << 16) | minor}
pub const fn SCS_GET_MAJOR_VERSION(version: scs_u32_t) -> scs_u32_t {(version >> 16) & 0xffff}
pub const fn SCS_GET_MINOR_VERSION(version: scs_u32_t) -> scs_u32_t {version & 0xffff}

/**
 * (@brief) Logs specified message to the game log.
 *
 * (@param type) Type of message. Controls generated prefixes and colors in console.
 * (@param message) Message to log.
 */
pub type scs_log_t = unsafe extern "system" fn (type_: scs_log_type_t, message: scs_string_t);

// Common initialization structures.

/**
 * (@brief) Initialization parameters common to most APIs provided
 * by the SDK.
 */
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scs_sdk_init_params_v100_t {
    /**
     * (@brief) Name of the game for display purposes.
     *
     * This is UTF8 encoded string containing name of the game
     * for display to the user. The exact format is not defined,
     * might be changed between versions and should be not parsed.
     *
     * This pointer will be never NULL.
     */
    pub game_name: scs_string_t,

    /**
     * (@brief) Identification of the game.
     *
     * If the library wants to identify the game to do any
     * per-game configuration, this is the field which should
     * be used.
     *
     * This string contains only following characters:
     * @li lower-cased letters
     * @li digits
     * @li underscore
     *
     * This pointer will be never NULL.
     */
    pub game_id: scs_string_t,

    /**
     * (@brief) Version of the game for purpose of the specific api
     * which is being initialized.
     *
     * Does NOT match the patch level of the game.
     */
    pub game_version: scs_u32_t,

    /**
     * @brief Explicit alignment for the 64 bit pointer.
     */
    #[cfg(target_pointer_width = "64")]
    pub _padding: scs_u32_t,

    /**
     * @brief Function used to write messages to the game log.
     *
     * Each message is printed on a separate line.
     *
     * This pointer will be never NULL.
     */
    pub log: scs_log_t,
}
scs_check_size!(scs_sdk_init_params_v100_t, 16, 32);
