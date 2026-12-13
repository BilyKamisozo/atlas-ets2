//! Points d'entrée exportés du plugin, conformément à `scssdk_telemetry.h`.

use crate::log;
use crate::sdk::{
    ScsResult, ScsTelemetryInitParamsV100, ScsU32,
    SCS_RESULT_OK, SCS_RESULT_UNSUPPORTED, SCS_TELEMETRY_VERSION_1_00,
};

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
