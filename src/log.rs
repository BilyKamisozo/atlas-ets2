//! Journalisation locale et relais vers `scs_log_t` (`scssdk.h`).

use crate::sdk::ScsLog;
use std::ffi::CString;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

// Ouverture paresseuse: le fichier n'est créé qu'au premier message.
// Le mutex sérialise les écritures éventuelles des callbacks du jeu.
static FILE_LOG: Mutex<Option<File>> = Mutex::new(None);

// Un pointeur de fonction reçu à l'initialisation reste valide jusqu'au
// shutdown selon le contrat SDK. Mutex protège son remplacement/lecture; nous
// copions le pointeur puis relâchons le verrou avant de rappeler le jeu, afin
// d'éviter une réentrance du logger sous verrou.
static GAME_LOG: Mutex<ScsLog> = Mutex::new(None);

/// Écrit une ligne horodatée dans `./atlas_log.txt`; les erreurs sont ignorées
/// afin qu'une panne de journalisation ne fasse pas échouer le plugin.
pub fn log(msg: &str) {
    let timestamp_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let line = format!("[ATLAS][{timestamp_ms}ms] {msg}\n");

    if let Ok(mut guard) = FILE_LOG.lock() {
        if guard.is_none() {
            *guard = OpenOptions::new()
                .create(true)
                .append(true)
                .open("./atlas_log.txt")
                .ok();
        }
        if let Some(file) = guard.as_mut() {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

/// Mémorise la fonction de log `scs_log_t` fournie dans `scssdk.h`.
pub fn set_game_log(ptr: ScsLog) {
    if let Ok(mut slot) = GAME_LOG.lock() {
        *slot = ptr;
    }
}

/// Envoie un message de type `SCS_LOG_TYPE_message` au jeu.
pub fn game_log(msg: &str) {
    send_game_log(0, msg);
}

/// Envoie un message de type `SCS_LOG_TYPE_error` au jeu.
pub fn game_error(msg: &str) {
    send_game_log(2, msg);
}

fn send_game_log(kind: i32, msg: &str) {
    let callback = GAME_LOG.lock().ok().and_then(|slot| *slot);
    let Some(callback) = callback else {
        return;
    };
    // Le SDK attend une chaîne C temporaire, valable pendant l'appel. Les NUL
    // intérieurs sont remplacés car ils ne peuvent pas être encodés en CString.
    let safe_msg = msg.replace('\0', "�");
    let Ok(c_msg) = CString::new(safe_msg) else {
        return;
    };
    // Pointeur de fonction C du jeu, reçu explicitement depuis les paramètres
    // d'initialisation (`scssdk.h`, typedef `scs_log_t`).
    unsafe { callback(kind, c_msg.as_ptr()) };
}
