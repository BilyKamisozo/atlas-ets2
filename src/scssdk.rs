// Traduction directe de scssdk.h et scssdk_telemetry.h en Rust.
// #[repr(C)] garantit que la mémoire est identique au C :
// le jeu et nous devons voir EXACTEMENT la même disposition d'octets.

use std::os::raw::{c_char, c_void};

pub type ScsU8 = u8;
pub type ScsU32 = u32;
pub type ScsS32 = i32;
pub type ScsU64 = u64;
pub type ScsFloat = f32;
pub type ScsString = *const c_char;
pub type ScsContext = *mut c_void;
pub type ScsTimestamp = u64;

// SCS_MAKE_VERSION(1, 1) : (major << 16) | minor
pub const SCS_TELEMETRY_VERSION_1_01: ScsU32 = (1 << 16) | 1;

// Codes de retour (scssdk.h)
pub const SCS_RESULT_ok: ScsS32 = 0;
pub const SCS_RESULT_unsupported: ScsS32 = -1;

// Types de valeurs (scssdk_value.h)
pub const SCS_VALUE_TYPE_bool: ScsU32 = 1;
pub const SCS_VALUE_TYPE_float: ScsU32 = 5;
pub const SCS_VALUE_TYPE_double: ScsU32 = 6;
// ... on ajoutera les autres au fur et à mesure

/// Équivalent de scs_value_t (scssdk_value.h). Fait 48 octets.
#[repr(C)]
pub union ScsValue {
    pub value_bool: ScsU8,
    pub value_float: ScsFloat,
    pub value_double: f64,
    // ... autres variantes ajoutées plus tard
}

/// scs_telemetry_register_for_channel_t : pointeur de fonction fourni par le jeu
pub type RegisterForChannel = unsafe extern "system" fn(
    name: ScsString,
    index: ScsU32,
    value_type: ScsU32,
    flags: ScsU32,
    callback: ScsChannelCallback,
    context: ScsContext,
) -> ScsS32;

/// Notre callback de channel, celui que NOUS fournissons au jeu
pub type ScsChannelCallback = unsafe extern "system" fn(
    name: ScsString,
    index: ScsU32,
    value: *const ScsValue,
    context: ScsContext,
);

/// Log fourni par le jeu
pub type ScsLog = unsafe extern "system" fn(log_type: ScsS32, message: ScsString);

/// scs_telemetry_init_params_v100_t, reconstituée d'après le header.
/// Layout (64 bits) : game_name(8) + game_id(8) + game_version(4) + padding(4)
/// + log(8) + 4 pointeurs de fonctions (8 chacun) = 64 octets ✔ (scs_check_size)
#[repr(C)]
pub struct ScsTelemetryInitParams {
    pub game_name: ScsString,
    pub game_id: ScsString,
    pub game_version: ScsU32,
    pub _padding: ScsU32,
    pub log: ScsLog,
    pub register_for_event: *const c_void,      // détaillé à l'étape suivante
    pub unregister_from_event: *const c_void,
    pub register_for_channel: RegisterForChannel,
    pub unregister_from_channel: *const c_void,
}