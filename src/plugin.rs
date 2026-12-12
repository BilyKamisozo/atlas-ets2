use crate::scssdk::*;
use std::ffi::CStr;

// Variables globales : on garde les fonctions du jeu pour les utiliser plus tard.
// unsafe nécessaire car une DLL vit dans le processus du jeu.
static mut REGISTER_FOR_CHANNEL: Option<RegisterForChannel> = None;
static mut GAME_LOG: Option<ScsLog> = None;

/// Petit utilitaire : écrire dans le log du jeu
unsafe fn log(message: &str) {
    if let Some(f) = GAME_LOG {
        let c = std::ffi::CString::new(message).unwrap();
        f(0, c.as_ptr()); // 0 = SCS_LOG_TYPE_message
    }
}

/// Notre callback de channel (pour l'instant : juste afficher qu'il est appelé)
unsafe extern "system" fn on_channel(_name: ScsString, _index: ScsU32, _value: *const ScsValue, _ctx: ScsContext) {
}

/// Point d'entrée : le jeu appelle cette fonction au démarrage.
/// #[no_mangle] = garde le nom exact "scs_telemetry_init" dans la DLL
#[unsafe(no_mangle)]
pub unsafe extern "system" fn scs_telemetry_init(
    version: ScsU32,
    params: *const ScsTelemetryInitParams,
) -> ScsS32 {
    if version != SCS_TELEMETRY_VERSION_1_01 {
        return SCS_RESULT_unsupported; // le jeu essaiera une version plus ancienne
    }
    let p = &*params;
    GAME_LOG = Some(p.log);
    REGISTER_FOR_CHANNEL = Some(p.register_for_channel);

    log("[ATLAS] Plugin chargé, télémétrie initialisée !");

    // S'abonner à un channel de test : la vitesse du camion, en float, chaque frame
    let speed = b"truck.speed\0".as_ptr() as ScsString;
    let r = REGISTER_FOR_CHANNEL.unwrap_unchecked()(
        speed,
        u32::MAX,          // SCS_U32_NIL : channel simple, pas indexé
        SCS_VALUE_TYPE_float,
        1,                 // SCS_TELEMETRY_CHANNEL_FLAG_each_frame
        on_channel,
        std::ptr::null_mut(),
    );
    log(&format!("[ATLAS] Enregistrement truck.speed -> code {}", r));

    SCS_RESULT_ok
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn scs_telemetry_shutdown() {
    log("[ATLAS] Plugin déchargé.");
}