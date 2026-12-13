//! Diagnostic périodique de l'état du camion.
//! Un thread séparé lit l'état partagé et écrit un résumé dans le log,
//! pour vérifier sans arrêter le jeu que les canaux alimentent bien
//! `TRUCK`.

use crate::log::log;
use super::state::TRUCK;
use std::time::Duration;
use crate::telemetry::IN_GAME;

/// Intervalle entre deux lignes de diagnostic.
const PERIODE: Duration = Duration::from_secs(1);

/// Nombre de lignes après lesquelles on logue aussi la position brute,
/// pour limiter le bruit tout en vérifiant `world.placement`.
const PERIODE_POSITION: u32 = 10;

/// Démarre le thread de diagnostic. À appeler une seule fois,
/// typiquement depuis `scs_telemetry_init` après les enregistrements.
pub fn demarrer() {
    std::thread::spawn(loop_diagnostic);
}

fn loop_diagnostic() {
    let mut compteur: u32 = 0;
    loop {
        std::thread::sleep(PERIODE);

        // Pas de diagnostic pendant la pause : les données n'évoluent pas.
        if !IN_GAME.load(std::sync::atomic::Ordering::Relaxed) {
            continue;
        }

        let Ok(truck) = TRUCK.lock() else {
            // Un mutex empoisonné ne doit pas tuer le diagnostic.
            continue;
        };

        // Pièces maîtresses : vitesse et braquages en une ligne.
        let ligne = format!(
            "[diag #{}] vitesse={:.1} m/s  input.steering={:+.3}  effective.steering={:+.3}  rapport={}",
            compteur, truck.speed_mps, truck.input_steering,
            truck.effective_steering, truck.engine_gear,
        );

        // Les grandeurs vectorielles/placement peuvent ne pas être
        // encore reçues (Option) : on les affiche seulement si présentes.
        let suite = match (
            truck.world_placement,
            truck.local_linear_velocity,
            truck.local_angular_acceleration,
        ) {
            (Some(p), Some(v), Some(a)) => format!(
                "  heading={:+.6} pitch={:+.6} roll={:+.6}  pos=({:.1}, {:.1}, {:.1})  v_loc=({:.2}, {:.2}, {:.2})  acc_ang=({:.3}, {:.3}, {:.3})",
                p.orientation[0], p.orientation[1], p.orientation[2],
                p.position[0], p.position[1], p.position[2],
                v.x, v.y, v.z,
                a.x, a.y, a.z,
            ),
            _ => "  (placement/vecteurs pas encore reçus)".to_string(),
        };

        log(&format!("{ligne}{suite}"));
        compteur += 1;
    }
}