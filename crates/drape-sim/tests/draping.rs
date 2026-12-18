//! End-to-end behaviour of the cloth solver.

use drape_sim::{
    Body, ClothMesh, ClothSimulation, Collider, FabricPreset, Garment, Pattern, Piece, Placement, SewnGarment, Sheet,
    SimulationSettings, mannequin,
};
use glam::{Vec2, Vec3, Vec3A};

const FRAME: f32 = 1.0 / 60.0;

fn simulate(mesh: &ClothMesh, preset: FabricPreset, body: Body, seconds: f32) -> ClothSimulation {
    let mut simulation = ClothSimulation::new(mesh, preset.fabric(), body, SimulationSettings::default());
    for _ in 0..(seconds / FRAME) as usize {
        simulation.step(FRAME);
    }
    simulation
}

fn lowest(simulation: &ClothSimulation) -> f32 {
    simulation.positions().map(|p| p.y).fold(f32::INFINITY, f32::min)
}

fn edge_stretch(mesh: &ClothMesh, simulation: &ClothSimulation) -> f32 {
    let positions: Vec<Vec3> = simulation.positions().collect();
    mesh.triangles()
        .flat_map(|[a, b, c]| [(a, b), (b, c), (c, a)])
        .map(|(a, b)| positions[a].distance(positions[b]) / mesh.positions[a].distance(mesh.positions[b]))
        .fold(1.0, f32::max)
}

#[test]
fn cloth_in_free_fall_follows_gravity() {
    // Garment scale: velocities come from position differences, so the test
    // stays near the origin where f32 resolves sub-millimetre substep motion.
    let mesh = Sheet::square(1.0, 4).build(Vec3::new(0.0, 3.0, 0.0));
    let settings = SimulationSettings {
        air_damping: 0.0,
        gravity_ramp: 0.0,
        ..SimulationSettings::default()
    };
    let mut simulation = ClothSimulation::new(&mesh, FabricPreset::Cotton.fabric(), Body::default(), settings);
    for _ in 0..30 {
        simulation.step(FRAME);
    }
    // Half of g·t² after half a second.
    let fallen = 3.0 - lowest(&simulation);
    assert!((fallen - 1.226).abs() < 0.02, "fell {fallen} m");
}

#[test]
fn cloth_lands_on_the_floor_without_passing_through() {
    let mesh = Sheet::square(1.0, 12).build(Vec3::new(0.0, 0.5, 0.0));
    let simulation = simulate(&mesh, FabricPreset::Cotton, Body::floor_only(), 2.0);
    let thickness = SimulationSettings::default().thickness;
    assert!(
        lowest(&simulation) >= thickness - 1e-4,
        "lowest {}",
        lowest(&simulation)
    );
}

#[test]
fn cloth_settles_and_the_simulation_stops() {
    let mesh = Sheet::square(0.6, 10).build(Vec3::new(0.0, 0.2, 0.0));
    let simulation = simulate(&mesh, FabricPreset::Cotton, Body::floor_only(), 5.0);
    assert!(simulation.is_at_rest());
}

#[test]
fn crumpled_pattern_cloth_settles_on_the_floor() {
    let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let square = Pattern::new("square", corners.map(|(x, y)| Vec2::new(x, y)).to_vec());
    let piece = Piece {
        pattern: square,
        placement: Placement::front(Vec3::ZERO),
    };
    let mut mesh = Garment {
        pieces: vec![piece],
        seams: Vec::new(),
    }
    .sew(0.025)
    .cloth;
    // Lay it out above the floor with waves deep enough to fold it on landing.
    for position in &mut mesh.positions {
        *position = Vec3::new(
            position.x,
            1.0 + 0.3 * (position.x * 9.0).sin() * (position.y * 7.0).cos(),
            position.y,
        );
    }
    let simulation = simulate(&mesh, FabricPreset::Cotton, Body::floor_only(), 8.0);
    assert!(simulation.is_at_rest());
}

#[test]
fn cloth_drapes_over_a_sphere_and_stays_outside_it() {
    let sphere = Collider::Sphere {
        center: Vec3A::new(0.0, 0.5, 0.0),
        radius: 0.3,
    };
    let mesh = Sheet::square(1.2, 24).build(Vec3::new(0.0, 0.9, 0.0));
    let simulation = simulate(
        &mesh,
        FabricPreset::Silk,
        Body::new(vec![Collider::floor(), sphere]),
        3.0,
    );

    let deepest = simulation
        .positions()
        .map(|p| sphere.closest_surface(p.into()).distance)
        .fold(f32::INFINITY, f32::min);
    assert!(deepest > 0.0, "a particle is {deepest} m inside the sphere");
    // The centre rests on top of the sphere while the edges hang down.
    assert!(simulation.positions().any(|p| p.y > 0.8));
    assert!(lowest(&simulation) < 0.5);
}

#[test]
fn stiff_fabric_barely_stretches() {
    let mesh = Sheet::square(1.0, 16).build(Vec3::new(0.0, 1.5, 0.0));
    let sphere = Collider::Sphere {
        center: Vec3A::new(0.0, 1.0, 0.0),
        radius: 0.2,
    };
    let simulation = simulate(&mesh, FabricPreset::Denim, Body::new(vec![sphere]), 1.5);
    let stretch = edge_stretch(&mesh, &simulation);
    assert!(stretch < 1.05, "edges stretched by {:.1}%", (stretch - 1.0) * 100.0);
}

#[test]
fn poncho_rests_on_the_mannequins_shoulders() {
    let mesh = Sheet::square(1.4, 32).with_hole(0.12).build(Vec3::new(0.0, 1.9, 0.0));
    let simulation = simulate(&mesh, FabricPreset::Cotton, mannequin(), 3.0);

    let highest = simulation.positions().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    assert!((1.40..1.65).contains(&highest), "highest point {highest}");
    assert!(lowest(&simulation) > 0.0);
    assert!(simulation.positions().all(|p| p.is_finite()));
}

#[test]
fn a_seamless_garment_drapes_from_the_start() {
    let garment = SewnGarment::seamless(Sheet::square(0.5, 4).build(Vec3::new(0.0, 1.0, 0.0)));
    let simulation = ClothSimulation::for_garment(
        &garment,
        FabricPreset::Cotton.fabric(),
        Body::floor_only(),
        SimulationSettings::default(),
    );
    assert!(!simulation.is_sewing());
}

#[test]
fn reset_restores_the_starting_shape() {
    let mesh = Sheet::square(1.0, 6).build(Vec3::new(0.0, 1.0, 0.0));
    let mut simulation = simulate(&mesh, FabricPreset::Silk, Body::floor_only(), 0.5);
    simulation.reset();

    assert!(!simulation.is_at_rest());
    assert!(
        simulation
            .positions()
            .zip(&mesh.positions)
            .all(|(now, start)| now == *start)
    );
}

#[test]
fn settled_simulation_ignores_further_steps() {
    let mesh = Sheet::square(0.5, 4).build(Vec3::new(0.0, 0.05, 0.0));
    let mut simulation = simulate(&mesh, FabricPreset::Denim, Body::floor_only(), 5.0);
    assert!(simulation.is_at_rest());

    let before: Vec<Vec3> = simulation.positions().collect();
    simulation.step(FRAME);
    assert!(simulation.positions().eq(before));
}
