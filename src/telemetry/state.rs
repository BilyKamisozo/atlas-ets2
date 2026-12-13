//! État partagé du camion, mis à jour par les callbacks de télémétrie.
//! Les callbacks écrivent ici ; la future logique de conduite lira ici.

/// À noter, braquer à gauche (input.steering négatif) fait diminuer le heading, et à droite l'augmente !

use crate::sdk::value::{DPlacement, FVec3};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct TruckState {
    /// Dernière valeur de "truck.speed", en m/s.
    pub speed_mps: f32,
    /// "truck.world.placement" : position monde + orientation.
    pub world_placement: Option<DPlacement>,
    /// "truck.local.velocity.linear" : vitesse dans le repère du camion, m/s.
    pub local_linear_velocity: Option<FVec3>,
    /// "truck.local.acceleration.angular" : accélération angulaire, rad/s².
    pub local_angular_acceleration: Option<FVec3>,
    /// "truck.input.steering" : braquage demandé <-1;1>.
    pub input_steering: f32,
    /// "truck.effective.steering" : braquage appliqué par la simulation <-1;1>.
    pub effective_steering: f32,
    /// "truck.engine.gear" : >0 avant, 0 neutre, <0 arrière.
    pub engine_gear: i32,
}

/// État global, protégé par un mutex (les callbacks sont appelés par le jeu,
/// potentiellement depuis son thread de rendu/simulation).
pub static TRUCK: Mutex<TruckState> = Mutex::new(TruckState {
    speed_mps: 0.0,
    world_placement: None,
    local_linear_velocity: None,
    local_angular_acceleration: None,
    input_steering: 0.0,
    effective_steering: 0.0,
    engine_gear: 0,
});

/// `true` tant que la simulation tourne ; `false` en pause, menu ou chargement.
/// Mis à jour par le callback d'événements, lu par le diagnostic puis le futur correcteur.
pub static IN_GAME: AtomicBool = AtomicBool::new(false);
