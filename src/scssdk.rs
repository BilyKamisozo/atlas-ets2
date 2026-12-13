//! Traduction Rust des déclarations du SDK SCS dont ATLAS a besoin.
//! Chaque élément cite son fichier source ; ne rien ajouter sans l'avoir lu dans le header.

use std::os::raw::c_void;
use std::os::raw::c_char;

// scssdk.h : #define SCS_U32_NIL (static_cast<scs_u32_t>(-1))
pub const SCS_U32_NIL: ScsU32 = u32::MAX;

// *** Codes de résultat (scssdk.h) ***

pub type ScsResult = i32; // typedef scs_s32_t scs_result_t (s32 => signé 32 bits)
pub const SCS_RESULT_OK: ScsResult = 0;
pub const SCS_RESULT_UNSUPPORTED: ScsResult = -1;

// *** Types de valeurs (scssdk_value.h) ***

pub type ScsValueType = u32; // typedef scs_u32_t scs_value_type_t
pub const SCS_VALUE_TYPE_INVALID: ScsValueType = 0;
pub const SCS_VALUE_TYPE_BOOL: ScsValueType = 1;
pub const SCS_VALUE_TYPE_S32: ScsValueType = 2;
pub const SCS_VALUE_TYPE_U32: ScsValueType = 3;
pub const SCS_VALUE_TYPE_FLOAT: ScsValueType = 5;

// *** Types à taille fixe (scssdk.h) ***

pub type ScsU32 = u32;

// scssdk_value.h : struct scs_value_t
#[repr(C)]
pub struct ScsValue {
    pub value_type: ScsValueType,
    pub _padding: ScsU32,
    pub value_float: f32, // on ne expose que ce dont on a besoin pour l'instant
} // ⚠ simplification assumée : l'union complète viendra plus tard


// *** Types de fonctions (scssdk_telemetry.h) ***

//typedef du callback qui est fournit au jeu (appel à chaque frame)
// scssdk_telemetry_channel.h : callback appelé par le jeu
pub type ScsTelemetryChannelCallback = unsafe extern "system" fn(
    name: *const c_char,
    index: ScsU32,
    value: *const ScsValue,
    context: *mut c_void,
);

// typedef de la fonction que LE JEU nous prête via les params d'init
// scssdk_telemetry_channel.h : fonction prêtée par le jeu
pub type ScsTelemetryRegisterForChannel = unsafe extern "system" fn(
    name: *const c_char,
    index: ScsU32,
    value_type: ScsValueType,
    flags: ScsU32,
    callback: Option<ScsTelemetryChannelCallback>,
    context: *mut c_void,
) -> ScsResult;

// *** Struct des paramètres d'initialisation (scssdk_telemetry.h) ***
#[repr(C)]
pub struct ScsTelemetryInitParamsV100 {
    pub common: ScsSdkInitParamsV100,
    pub register_for_event: *const c_void, // pas encore utilisé
    pub unregister_from_event: *const c_void, // ces 3 pointeurs :
    pub register_for_channel: ScsTelemetryRegisterForChannel, // celui qu'on garde
    pub unregister_from_channel: *const c_void,
}

// Traduction de scs_sdk_init_params_v100_t
#[repr(C)]
pub struct ScsSdkInitParamsV100 {
    pub game_name: *const c_char,        // nom du jeu, UTF-8, jamais NULL
    pub game_id: *const c_char,          // ex. "ets2", juste [a-z0-9_]
    pub game_version: ScsU32,
    pub _padding: ScsU32,                // alignement explicite en 64 bits
    pub log: ScsLog,                     // fonction de log fournie par le jeu !
}

// scssdk.h : typedef SCSAPI_VOID_FPTR(scs_log_t)(const scs_log_type_t, const scs_string_t)
pub type ScsLog = unsafe extern "system" fn(log_type: ScsResult, message: *const c_char);

// scssdk_telemetry.h ligne 26 : SCS_TELEMETRY_VERSION_1_00 = SCS_MAKE_VERSION(1, 0)
// scssdk.h ligne 134 : SCS_MAKE_VERSION(major, minor) = ((major << 16) | minor)
// => (1 << 16) | 0 = 0x0001_0000
pub const SCS_TELEMETRY_VERSION_1_00: ScsU32 = 0x0001_0000;