//! Plugin : les fonctions que le jeu ETS2 va chercher dans la DLL.
use std::os::raw::{c_char, c_void};
use crate::log::log;
use crate::scssdk::*;

// L'adresse de la fonction du jeu, gardée entre init et l'enregistrement.
// static mut = warnings en Rust 2024, acceptés pour l'instant.
static mut REGISTER_FOR_CHANNEL: Option<ScsTelemetryRegisterForChannel> = None;

/// *** ON_SPEED ***
unsafe extern "system" fn on_speed(
    _name: *const c_char,
    _index: ScsU32,
    value: *const ScsValue,
    _context: *mut c_void,
) {
    if value.is_null() {
        return;
    }
    let v = &*value;
    log(&format!("vitesse = {:.1} m/s", v.value_float));
}

/// *** SCS_TELEMETRY_INIT ***
#[unsafe(no_mangle)]
pub unsafe extern "system" fn scs_telemetry_init(version: ScsU32, params: *const ScsTelemetryInitParamsV100) -> ScsResult {
    //test
    log(&format!("sizeof params Rust = {}", std::mem::size_of::<ScsTelemetryInitParamsV100>()));

    if params.is_null() {
        return SCS_RESULT_UNSUPPORTED;
    }
    if version != SCS_TELEMETRY_VERSION_1_00 {
        return SCS_RESULT_UNSUPPORTED; // le jeu essaiera une autre version
    }
    let p = &*params; //déréférence le pointeur brut en référence
    REGISTER_FOR_CHANNEL = Some(p.register_for_channel);

    let register = REGISTER_FOR_CHANNEL.expect("register_for_channel manquant");
    let name = b"truck.speed\0"; // chaîne C : terminée par \0
    let r = register(
        name.as_ptr() as *const c_char,
        SCS_U32_NIL,            // canal simple, non indexé
        SCS_VALUE_TYPE_FLOAT,   // la valeur reçue sera un f32
        0,                      // flags : aucun
        Some(on_speed),         // notre callback
        std::ptr::null_mut(),   // contexte perso : non utilisé
    );
    log(&format!("enregistrement truck.speed -> code {r}"));

    log("scs_telemetry_init(): Scs telemetry initialization complete.");
    SCS_RESULT_OK
}

/// *** SCS_TELEMETRY_SHUTDOWN ***
#[unsafe(no_mangle)]
pub unsafe extern "system" fn scs_telemetry_shutdown() {
    REGISTER_FOR_CHANNEL = None;
    log("scs_telemetry_shutdown(): Scs telemetry shutdown.");
}

