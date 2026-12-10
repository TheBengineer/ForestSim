//! ne-beta: beta NE stand simulator. Wave 1 provides the frozen contracts
//! (state, light interface, parameters, output, RNG). See CONTRACTS.md.
//!
//! Units inside the engine are SI (m, g, g C, mol PAR). Imperial units
//! appear only in the output layer (`output`).

pub mod state;
pub mod species;
pub mod params;
pub mod output;
pub mod rng;
pub mod geom;
pub mod carbon;
pub mod leaf;
pub mod alloc;
pub mod lateral;
pub mod mortality;
pub mod recruit;
pub mod sim;
pub mod grow;
pub mod grow_shared;
pub mod verify;
pub mod light;
pub mod wasm;
