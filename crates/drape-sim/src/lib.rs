//! Cloth simulation for draping garments over a body.
//!
//! The solver is small-step XPBD (Macklin et al. 2019): many short substeps
//! with a single constraint pass each, which converges faster than many
//! iterations of one long step and keeps stiff fabric stable.
//!
//! The crate knows nothing about rendering. It turns a [`ClothMesh`] and a
//! [`Body`] into particle positions; front-ends read them every frame.
//!
//! ```
//! use drape_sim::{Body, ClothSimulation, FabricPreset, Sheet, SimulationSettings};
//! use glam::Vec3;
//!
//! let cloth = Sheet::square(1.0, 8).build(Vec3::new(0.0, 1.0, 0.0));
//! let mut simulation = ClothSimulation::new(
//!     &cloth,
//!     FabricPreset::Cotton.fabric(),
//!     Body::floor_only(),
//!     SimulationSettings::default(),
//! );
//! for _ in 0..30 {
//!     simulation.step(1.0 / 60.0); // half a second at 60 Hz
//! }
//! assert!(simulation.positions().all(|p| p.y < 1.0));
//! ```

mod body;
mod cloth;
mod fabric;
mod garment;
mod pattern;
mod settings;
mod solver;

pub use body::{Body, Collider, Contact, SurfaceMesh, SurfacePoint, mannequin, tessellate};
pub use cloth::{ClothMesh, Sheet, Topology};
pub use fabric::{Fabric, FabricPreset, UnknownFabric};
pub use garment::{Garment, Piece, Placement, Seam, SeamEdge, SewnGarment, sleeveless_top};
pub use pattern::{Pattern, PatternMesh, mesh_pattern};
pub use settings::SimulationSettings;
pub use solver::{
    ClothSimulation, DistanceConstraints, FixedStep, Link, RestCheck, SimulationParts, SimulationProgress, StepForces,
    Stitches,
};
