//! Télémétrie ETS2 : état partagé et abonnements aux canaux SCS.
pub mod channels;
pub mod state;
pub mod diagnostics;

pub use channels::*;
pub use state::*;
pub use diagnostics::*;