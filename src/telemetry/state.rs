//! État partagé du camion, mis à jour par les callbacks de télémétrie.
//! Les callbacks écrivent ici ; la future logique de conduite lira ici.

use std::sync::Mutex;

#[derive(Default)]
pub struct TruckState {
    /// Dernière valeur de "truck.speed", en m/s.
    pub speed_mps: f32,
}

/// État global, protégé par un mutex (les callbacks sont appelés par le jeu,
/// potentiellement depuis son thread de rendu/simulation).
pub static TRUCK: Mutex<TruckState> = Mutex::new(TruckState { speed_mps: 0.0 });
