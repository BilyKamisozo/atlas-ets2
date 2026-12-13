//! Déclarations de `scssdk_telemetry.h`, `scssdk_telemetry_channel.h`,
//! `scssdk_telemetry_event.h` et des types communs de `scssdk.h` (SCS SDK).

use core::ffi::{c_char, c_void};
use super::{ScsResult, ScsU32, ScsValue, ScsValueType};

/// Type C `scs_string_t` (`scssdk.h`) : pointeur vers une chaîne terminée par NUL.
pub type ScsString = *const c_char;

/// Type C `scs_context_t` (`scssdk.h`) : contexte opaque transmis aux callbacks.
pub type ScsContext = *mut c_void;

/// Type C `scs_event_t` (`scssdk_telemetry_event.h`).
pub type ScsEvent = ScsU32;

/// Type C `scs_log_type_t` (`scssdk.h`).
pub type ScsLogType = ScsResult;

/// Callback C `scs_log_t` (`scssdk.h`), défini par `SCSAPI_VOID_FPTR` / `SCSAPIFUNC`.
pub type ScsLog = Option<unsafe extern "system" fn(log_type: ScsLogType, message: ScsString)>;

/// Callback C `scs_telemetry_event_callback_t` (`scssdk_telemetry_event.h`).
/// `event_info` est opaque : son contenu dépend de l’événement reçu.
pub type ScsTelemetryEventCallback = Option<
    unsafe extern "system" fn(event: ScsEvent, event_info: *const c_void, context: ScsContext),
>;

/// Callback C `scs_telemetry_channel_callback_t`
/// (`scssdk_telemetry_channel.h`), déclaré avec `SCSAPI_VOID_FPTR` / `SCSAPIFUNC`.
pub type ScsTelemetryChannelCallback = Option<
    unsafe extern "system" fn(
        name: ScsString,
        index: ScsU32,
        value: *const ScsValue,
        context: ScsContext,
    ),
>;

/// Type C `scs_telemetry_register_for_channel_t` de
/// `scssdk_telemetry_channel.h` ; `SCSAPI_RESULT_FPTR` utilise `SCSAPIFUNC`.
pub type ScsTelemetryRegisterForChannel = Option<
    unsafe extern "system" fn(
        name: ScsString,
        index: ScsU32,
        value_type: ScsValueType,
        flags: ScsU32,
        callback: ScsTelemetryChannelCallback,
        context: ScsContext,
    ) -> ScsResult,
>;

/// Type C `scs_telemetry_unregister_from_channel_t` de
/// `scssdk_telemetry_channel.h` ; `SCSAPI_RESULT_FPTR` utilise `SCSAPIFUNC`.
pub type ScsTelemetryUnregisterFromChannel = Option<
    unsafe extern "system" fn(
        name: ScsString,
        index: ScsU32,
        value_type: ScsValueType,
    ) -> ScsResult,
>;

/// Type C `scs_telemetry_register_for_event_t` de
/// `scssdk_telemetry_event.h` ; `SCSAPI_RESULT_FPTR` utilise `SCSAPIFUNC`.
pub type ScsTelemetryRegisterForEvent = Option<
    unsafe extern "system" fn(
        event: ScsEvent,
        callback: ScsTelemetryEventCallback,
        context: ScsContext,
    ) -> ScsResult,
>;

/// Type C `scs_telemetry_unregister_from_event_t` de
/// `scssdk_telemetry_event.h` ; `SCSAPI_RESULT_FPTR` utilise `SCSAPIFUNC`.
pub type ScsTelemetryUnregisterFromEvent =
    Option<unsafe extern "system" fn(event: ScsEvent) -> ScsResult>;

/// Paramètres communs, structure C `scs_sdk_init_params_v100_t` (`scssdk.h`).
/// Le SDK ajoute `_padding` sur les architectures 64 bits pour aligner `log`.
#[repr(C)]
pub struct ScsSdkInitParamsV100 {
    /// `game_name` C : nom d’affichage du jeu, non nul.
    pub game_name: ScsString,
    /// `game_id` C : identifiant du jeu, non nul.
    pub game_id: ScsString,
    /// Version du jeu (`game_version` C).
    pub game_version: ScsU32,
    /// Champ de remplissage C explicite, présent uniquement en 64 bits.
    #[cfg(target_pointer_width = "64")]
    pub _padding: ScsU32,
    /// Callback de journalisation du SDK (`log` C).
    pub log: ScsLog,
}

/// Paramètres d’initialisation, structure C
/// `scs_telemetry_init_params_v100_t` (`scssdk_telemetry.h`).
/// La base C++ vide n’ajoute aucun champ : viennent ensuite `common` puis
/// les quatre fonctions d’inscription/désinscription de l’API.
#[repr(C)]
pub struct ScsTelemetryInitParamsV100 {
    /// Champs communs d’initialisation du SDK (`common`, `scssdk.h`).
    pub common: ScsSdkInitParamsV100,
    /// Fonction C `register_for_event` (`scssdk_telemetry.h`).
    pub register_for_event: ScsTelemetryRegisterForEvent,
    /// Fonction C `unregister_from_event` (`scssdk_telemetry.h`).
    pub unregister_from_event: ScsTelemetryUnregisterFromEvent,
    /// Fonction C `register_for_channel` (`scssdk_telemetry.h`).
    pub register_for_channel: ScsTelemetryRegisterForChannel,
    /// Fonction C `unregister_from_channel` (`scssdk_telemetry.h`).
    pub unregister_from_channel: ScsTelemetryUnregisterFromChannel,
}

/// Drapeau C `SCS_TELEMETRY_CHANNEL_FLAG_none` (`scssdk_telemetry_channel.h`).
pub const SCS_TELEMETRY_CHANNEL_FLAG_NONE: ScsU32 = 0x0000_0000;
/// Drapeau C `SCS_TELEMETRY_CHANNEL_FLAG_each_frame` (`scssdk_telemetry_channel.h`).
pub const SCS_TELEMETRY_CHANNEL_FLAG_EACH_FRAME: ScsU32 = 0x0000_0001;
/// Drapeau C `SCS_TELEMETRY_CHANNEL_FLAG_no_value` (`scssdk_telemetry_channel.h`).
pub const SCS_TELEMETRY_CHANNEL_FLAG_NO_VALUE: ScsU32 = 0x0000_0002;

/// Événement C `SCS_TELEMETRY_EVENT_paused` : jeu mis en pause (menu, Échap…).
pub const SCS_TELEMETRY_EVENT_PAUSED: ScsEvent = 3;
/// Événement C `SCS_TELEMETRY_EVENT_started` : la simulation reprend.
pub const SCS_TELEMETRY_EVENT_STARTED: ScsEvent = 4;
