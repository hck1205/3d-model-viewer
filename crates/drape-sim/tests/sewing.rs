//! A garment sewn from flat pattern pieces onto the mannequin.

use drape_sim::{ClothSimulation, FabricPreset, SimulationSettings, mannequin, sleeveless_top};

const FRAME: f32 = 1.0 / 60.0;
const SPACING: f32 = 0.025;

/// A cotton top laid out around the mannequin, ready to sew.
fn top_simulation() -> ClothSimulation {
    let sewn = sleeveless_top().sew(SPACING);
    ClothSimulation::for_garment(
        &sewn,
        FabricPreset::Cotton.fabric(),
        mannequin(),
        SimulationSettings::default(),
    )
}

fn sew_top(seconds: f32) -> ClothSimulation {
    let mut simulation = top_simulation();
    for _ in 0..(seconds / FRAME) as usize {
        simulation.step(FRAME);
    }
    simulation
}

#[test]
fn seams_start_open() {
    assert!(sew_top(0.0).widest_seam_gap() > 0.3);
}

#[test]
fn seams_close_quickly_and_draping_follows() {
    let simulation = sew_top(0.25);
    assert!(!simulation.is_sewing());
    assert!(
        simulation.widest_seam_gap() < 0.008,
        "gap {:.3} m",
        simulation.widest_seam_gap()
    );
}

#[test]
fn seams_stay_closed_under_gravity() {
    let simulation = sew_top(3.0);
    assert!(
        simulation.widest_seam_gap() < 0.01,
        "gap {:.3} m",
        simulation.widest_seam_gap()
    );
}

#[test]
fn nothing_falls_while_sewing() {
    let start = sew_top(0.0).positions().map(|p| p.y).sum::<f32>();
    let simulation = sew_top(1.0 / 60.0);
    assert!(simulation.is_sewing());
    let mean_drop = (start - simulation.positions().map(|p| p.y).sum::<f32>()) / simulation.particle_count() as f32;
    assert!(mean_drop.abs() < 0.01, "mean drop {mean_drop}");
}

#[test]
fn the_sewn_top_comes_to_rest() {
    let mut simulation = top_simulation();
    let mut seconds = 0.0;
    while !simulation.is_at_rest() {
        simulation.step(FRAME);
        seconds += FRAME;
    }
    assert!(seconds < SimulationSettings::default().max_duration, "never settled");
}

#[test]
fn the_top_hangs_from_the_shoulders() {
    let simulation = sew_top(3.0);
    let highest = simulation.positions().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let lowest = simulation.positions().map(|p| p.y).fold(f32::INFINITY, f32::min);
    // Shoulders top out at 1.50 m; the hem should hang near hip level.
    assert!((1.45..1.60).contains(&highest), "highest {highest}");
    assert!((0.6..0.9).contains(&lowest), "lowest {lowest}");
    assert!(simulation.positions().all(|p| p.is_finite()));
}

#[test]
fn the_sewn_top_stays_outside_the_body() {
    let simulation = sew_top(3.0);
    let body = mannequin();
    let inside = simulation
        .positions()
        .filter(|p| {
            let mut point = glam::Vec3A::from(*p);
            body.push_out(&mut point, 0.0).is_some()
        })
        .count();
    assert_eq!(inside, 0, "{inside} particles inside the mannequin");
}
