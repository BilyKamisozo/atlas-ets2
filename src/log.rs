use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

/// Écrit une ligne horodatée dans le log d'ATLAS.
/// Ignore silencieusement toute erreur : un plugin ne doit jamais faire planter le jeu.
pub fn log(message: &str) {
    // Horodatage : secondes + millisecondes depuis l'époque Unix
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);

    // Millisecondes -> date lisible. Pour rester simple sans dépendance :
    // on logge les ms brutes. (On passera à chrono plus tard si besoin.)
    let line = format!("[ATLAS][{now}ms] {message}\n");

    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)      // crée le fichier s'il n'existe pas
        .append(true)      // ajoute à la fin au lieu d'écraser
        .open("D:\\temp\\atlas.log")
    {
        let _ = f.write_all(line.as_bytes());
    }
}