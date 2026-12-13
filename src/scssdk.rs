//! Traduction Rust des déclarations du SDK SCS dont ATLAS a besoin.
//! Chaque élément cite son fichier source ; ne rien ajouter sans l'avoir lu dans le header.

use std::os::raw::c_void;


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

// *** Types de fonctions (scssdk_telemetry.h) ***

//typedef du callback qui est fournit au jeu (appel à chaque frame)
pub type ScsTelemetryChannelCallback = unsafe extern "system" fn(
    channel_id: ScsU32, // scs_channel_t (scssdk_telemetry_channel.h)
    value: *const c_void, // pointeur vers la valeur du canal
    value_size: ScsU32, // taille en octets de la valeur du canal
    base: *mut c_void, // contexte perso transmis à l'enregistrement
);

// typedef de la fonction que LE JEU nous prête via les params d'init
pub type ScsTelemetryRegisterForChannel = unsafe extern "system" fn(
    channel_id: ScsU32,
    flags: ScsU32,
    callback: Option<ScsTelemetryChannelCallback>,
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
    pub version: ScsU32,
    pub get_next_version: *const c_void,
}

// scssdk_telemetry.h ligne 26 : SCS_TELEMETRY_VERSION_1_00 = SCS_MAKE_VERSION(1, 0)
// scssdk.h ligne 134 : SCS_MAKE_VERSION(major, minor) = ((major << 16) | minor)
// => (1 << 16) | 0 = 0x0001_0000
pub const SCS_TELEMETRY_VERSION_1_00: ScsU32 = 0x0001_0000;