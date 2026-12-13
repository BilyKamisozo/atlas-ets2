//! Points d'entrée exportés du plugin, conformément à `scssdk_telemetry.h`.

use crate::log;
use crate::sdk::{
    ScsResult, ScsTelemetryInitParamsV100, ScsU32,
    SCS_RESULT_OK, SCS_RESULT_UNSUPPORTED, SCS_TELEMETRY_VERSION_1_00,
    SCS_TELEMETRY_EVENT_PAUSED, SCS_TELEMETRY_EVENT_STARTED,
};
use crate::telemetry::state::IN_GAME;
use std::sync::atomic::Ordering;


/// Callback unique pour les événements paused/started.
/// Le SDK ne fournit pas de payload pour ces deux événements :
/// `event_info` peut être ignoré sans risque.
unsafe extern "system" fn on_event(
    event: ScsU32,
    _event_info: *const core::ffi::c_void,
    _context: *mut core::ffi::c_void,
) {
    match event {
        SCS_TELEMETRY_EVENT_STARTED => {
            IN_GAME.store(true, Ordering::Relaxed);
            log::log("Événement started : simulation en cours.");
        }
        SCS_TELEMETRY_EVENT_PAUSED => {
            IN_GAME.store(false, Ordering::Relaxed);
            log::log("Événement paused : jeu en pause/menu.");
        }
        _ => {}
    }
}

/// Initialisation appelée par le jeu (prototype `scs_telemetry_init` du SDK).
#[unsafe(no_mangle)]
pub unsafe extern "system" fn scs_telemetry_init(
    version: ScsU32,
    params: *const ScsTelemetryInitParamsV100,
) -> ScsResult {
    if version != SCS_TELEMETRY_VERSION_1_00 || params.is_null() {
        return SCS_RESULT_UNSUPPORTED;
    }
    // Le contrat SCS fournit un pointeur valide pour la version annoncée;
    // il est vérifié non nul avant d'en lire les champs.
    let params = unsafe { &*params };
    log::set_game_log(params.common.log);
    crate::telemetry::channels::register_all(params.register_for_channel);
    if let Some(register_event) = params.register_for_event {
        let r1 = register_event(SCS_TELEMETRY_EVENT_STARTED, Some(on_event), std::ptr::null_mut());
        let r2 = register_event(SCS_TELEMETRY_EVENT_PAUSED, Some(on_event), std::ptr::null_mut());
        log::log(&format!("Événements started/paused -> codes {r1}, {r2}"));
    } else {
        log::log("Fonction register_for_event absente des paramètres du SDK.");
    }
    crate::telemetry::diagnostics::demarrer();
    log::log("Diagnostic démarré.");
    log::log("scs_telemetry_init(): initialisation ATLAS terminée.");
    SCS_RESULT_OK
}

/// Arrêt appelé par le jeu lorsque le plugin accepte la fonction de shutdown.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn scs_telemetry_shutdown() {
    log::log("scs_telemetry_shutdown(): arrêt ATLAS.");
    // La désinscription sera ajoutée lorsque l'arrêt gérera les abonnements.
}
