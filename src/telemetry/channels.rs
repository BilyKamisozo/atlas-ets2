//! Callbacks et enregistrement des canaux définis par les en-têtes SCS.
//! `truck.speed` et son type float sont déclarés dans
//! `scssdk_telemetry_truck_common_channels.h`; API d'inscription dans
//! `scssdk_telemetry_channel.h`.

use crate::log::log;
use crate::sdk::*;
use super::state::TRUCK;
use std::ffi::CString;

/// Callback pour `truck.speed`: stocke seulement la valeur courante,
/// sans formater de chaîne à chaque mise à jour du jeu.
unsafe extern "system" fn on_speed(
    _name: ScsString,
    _index: ScsU32,
    value: *const ScsValue,
    _context: ScsContext,
) {
    if value.is_null() {
        return;
    }
    // Le SDK garantit que `value` pointe vers une scs_value_t valide pendant
    // le callback; vérification préalable contre le pointeur nul ci-dessus.
    let speed_mps = unsafe { (*value).as_f32() };
    if let Ok(mut truck) = TRUCK.lock() {
        truck.speed_mps = speed_mps;
    }
}

/// Inscrit un canal sous son nom C. Retourne le code de résultat du SDK.
fn register_channel(
    register: unsafe extern "system" fn(
        ScsString,
        ScsU32,
        ScsValueType,
        ScsU32,
        ScsTelemetryChannelCallback,
        ScsContext,
    ) -> ScsResult,
    name: &str,
    value_type: ScsValueType,
    callback: ScsTelemetryChannelCallback,
) -> ScsResult {
    let c_name = match CString::new(name) {
        Ok(name) => name,
        Err(_) => return SCS_RESULT_INVALID_PARAMETER,
    };
    // L'appel du pointeur fourni par le SDK est unsafe (voir typedef
    // `scs_telemetry_register_for_channel_t` dans scssdk_telemetry_channel.h).
    unsafe {
        register(
            c_name.as_ptr(),
            SCS_U32_NIL, // Canal non indexé, convention documentée par le SDK.
            value_type,
            SCS_TELEMETRY_CHANNEL_FLAG_NONE,
            callback,
            std::ptr::null_mut(), // Aucun contexte utilisateur nécessaire.
        )
    }
}

/// Enregistre les canaux du plugin via la fonction passée par le jeu.
pub fn register_all(register: ScsTelemetryRegisterForChannel) {
    let Some(register) = register else {
        log("Fonction register_for_channel absente des paramètres du SDK.");
        return;
    };
    let result = register_channel(
        register,
        "truck.speed",
        SCS_VALUE_TYPE_FLOAT,
        Some(on_speed),
    );
    log(&format!("enregistrement truck.speed -> code {result}"));
}
