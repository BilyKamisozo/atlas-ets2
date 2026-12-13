//! Callbacks et enregistrement des canaux définis par les en-têtes SCS.
//! `truck.speed` et son type float sont déclarés dans
//! `scssdk_telemetry_truck_common_channels.h`; API d'inscription dans
//! `scssdk_telemetry_channel.h`.

use crate::log::log;
use crate::sdk::*;
use super::state::TRUCK;
use std::ffi::CString;

use std::sync::atomic::{AtomicU32, Ordering};

/// Compteur de débogage pour loguer périodiquement le placement brut.
static COUNT_PLACEMENT: AtomicU32 = AtomicU32::new(0);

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

/// Callback pour "truck.world.placement" (dplacement).
unsafe extern "system" fn on_world_placement(
    _name: ScsString, _index: ScsU32, value: *const ScsValue, _context: ScsContext,
) {
    if value.is_null() { return; }
    let p = unsafe { (*value).as_dplacement() };
    // Débogage temporaire : une valeur brute sur 50, avec toutes les
    // composantes, pour vérifier où se trouve réellement le heading.
    let n = COUNT_PLACEMENT.fetch_add(1, Ordering::Relaxed);
    if n % 50 == 0 {
        log(&format!("placement brut: pos=({:?}) orient=({:?})",
                     p.position, p.orientation));
    }
    if let Ok(mut truck) = TRUCK.lock() {
        truck.world_placement = Some(p);
    }
}

/// Callback pour "truck.local.velocity.linear" (fvector).
unsafe extern "system" fn on_local_velocity(
    _name: ScsString, _index: ScsU32, value: *const ScsValue, _context: ScsContext,
) {
    if value.is_null() { return; }
    let v = unsafe { (*value).as_fvec3() };
    if let Ok(mut truck) = TRUCK.lock() {
        truck.local_linear_velocity = Some(v);
    }
}

/// Callback pour "truck.local.acceleration.angular" (fvector).
unsafe extern "system" fn on_angular_acceleration(
    _name: ScsString, _index: ScsU32, value: *const ScsValue, _context: ScsContext,
) {
    if value.is_null() { return; }
    let v = unsafe { (*value).as_fvec3() };
    if let Ok(mut truck) = TRUCK.lock() {
        truck.local_angular_acceleration = Some(v);
    }
}

/// Callback pour "truck.input.steering" (float).
unsafe extern "system" fn on_input_steering(
    _name: ScsString, _index: ScsU32, value: *const ScsValue, _context: ScsContext,
) {
    if value.is_null() { return; }
    let v = unsafe { (*value).as_f32() };
    if let Ok(mut truck) = TRUCK.lock() {
        truck.input_steering = v;
    }
}

/// Callback pour "truck.effective.steering" (float).
unsafe extern "system" fn on_effective_steering(
    _name: ScsString, _index: ScsU32, value: *const ScsValue, _context: ScsContext,
) {
    if value.is_null() { return; }
    let v = unsafe { (*value).as_f32() };
    if let Ok(mut truck) = TRUCK.lock() {
        truck.effective_steering = v;
    }
}

/// Callback pour "truck.engine.gear" (s32).
unsafe extern "system" fn on_engine_gear(
    _name: ScsString, _index: ScsU32, value: *const ScsValue, _context: ScsContext,
) {
    if value.is_null() { return; }
    // s32 = 4 octets signés au même offset que le float dans l'union.
    let v = unsafe { i32::from_ne_bytes([
        (*value).octet(0), (*value).octet(1), (*value).octet(2), (*value).octet(3),
    ]) };
    if let Ok(mut truck) = TRUCK.lock() {
        truck.engine_gear = v;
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
    let channels: &[(&str, ScsValueType, ScsTelemetryChannelCallback)] = &[
        ("truck.speed", SCS_VALUE_TYPE_FLOAT, Some(on_speed)),
        ("truck.world.placement", SCS_VALUE_TYPE_DPLACEMENT, Some(on_world_placement)),
        ("truck.local.velocity.linear", SCS_VALUE_TYPE_FVECTOR, Some(on_local_velocity)),
        ("truck.local.acceleration.angular", SCS_VALUE_TYPE_FVECTOR, Some(on_angular_acceleration)),
        ("truck.input.steering", SCS_VALUE_TYPE_FLOAT, Some(on_input_steering)),
        ("truck.effective.steering", SCS_VALUE_TYPE_FLOAT, Some(on_effective_steering)),
        ("truck.engine.gear", SCS_VALUE_TYPE_S32, Some(on_engine_gear)),
    ];
    for (name, value_type, callback) in channels {
        let result = register_channel(register, name, *value_type, *callback);
        log(&format!("Enregistrement {name} -> code {result}"));
    }
}
