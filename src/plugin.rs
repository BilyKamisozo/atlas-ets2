//! Plugin : les fonctions que le jeu ETS2 va chercher dans la DLL.
use std::os::raw::c_void;
use crate::log::log;
use crate::scssdk::*;
use crate::scssdk::*;

// L'adresse de la fonction du jeu, gardée entre init et l'enregistrement.
// static mut = warnings en Rust 2024, acceptés pour l'instant.
static mut REGISTER_FOR_CHANNEL: Option<ScsTelemetryRegisterForChannel> = None;

#[unsafe(no_mangle)]
pub unsafe extern "stdcall" fn scs_telemetry_init(version: ScsU32, params: *const ScsTelemetryInitParamsV100) -> ScsResult {
    if params.is_null() {
        return SCS_RESULT_UNSUPPORTED;
    }
    if version != SCS_TELEMETRY_VERSION_1_00 {
        return SCS_RESULT_UNSUPPORTED; // le jeu essaiera une autre version
    }
    let p = &*params; //déréférence le pointeur brut en référence
    REGISTER_FOR_CHANNEL = Some(p.register_for_channel);
    log("scs_telemetry_init(): Scs telemetry initialization complete.");
    SCS_RESULT_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn scs_telemetry_shutdown() {
    REGISTER_FOR_CHANNEL = None;
    log("scs_telemetry_shutdown(): Scs telemetry shutdown.");
}