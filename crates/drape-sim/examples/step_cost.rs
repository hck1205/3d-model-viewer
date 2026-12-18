//! Measures the cost of one 60 Hz simulation step for the demo garments.
//!
//! `cargo run -p drape-sim --release --example step_cost`

use std::time::Instant;

use drape_sim::{ClothSimulation, FabricPreset, Sheet, SimulationSettings, mannequin, sleeveless_top};
use glam::Vec3;

const STEPS: u32 = 120;

fn main() {
    for segments in [32, 48, 64] {
        let cloth = Sheet::square(1.4, segments)
            .with_hole(0.08)
            .build(Vec3::new(0.0, 1.56, 0.0));
        let simulation = ClothSimulation::new(
            &cloth,
            FabricPreset::Cotton.fabric(),
            mannequin(),
            SimulationSettings::default(),
        );
        measure(&format!("poncho, {segments} segments"), simulation);
    }
    for spacing in [0.03, 0.025, 0.02] {
        let sewn = sleeveless_top().sew(spacing);
        let simulation = ClothSimulation::for_garment(
            &sewn,
            FabricPreset::Cotton.fabric(),
            mannequin(),
            SimulationSettings::default(),
        );
        measure(&format!("top, {} mm triangles", spacing * 1000.0), simulation);
    }
}

fn measure(label: &str, mut simulation: ClothSimulation) {
    let start = Instant::now();
    for _ in 0..STEPS {
        simulation.step(1.0 / 60.0);
    }
    let per_step = start.elapsed().as_secs_f64() * 1000.0 / f64::from(STEPS);
    println!(
        "{label:<24} {:>5} particles, {:>6} constraints, {per_step:.2} ms per step",
        simulation.particle_count(),
        simulation.constraint_count(),
    );
}
