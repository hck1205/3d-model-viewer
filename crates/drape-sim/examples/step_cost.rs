//! Measures the cost of one 60 Hz simulation step for the poncho demo.
//!
//! `cargo run -p drape-sim --release --example step_cost`

use std::time::Instant;

use drape_sim::{ClothSimulation, FabricPreset, Sheet, SimulationSettings, mannequin};
use glam::Vec3;

fn main() {
    for segments in [32, 48, 64] {
        let cloth = Sheet::square(1.4, segments).with_hole(0.12).build(Vec3::new(0.0, 1.9, 0.0));
        let mut simulation =
            ClothSimulation::new(&cloth, FabricPreset::Cotton.fabric(), mannequin(), SimulationSettings::default());

        let steps = 120;
        let start = Instant::now();
        for _ in 0..steps {
            simulation.step(1.0 / 60.0);
        }
        let per_step = start.elapsed().as_secs_f64() * 1000.0 / f64::from(steps);
        println!(
            "{segments:>3} segments: {:>5} particles, {:>6} constraints, {per_step:.2} ms per step",
            simulation.particle_count(),
            simulation.constraint_count(),
        );
    }
}
