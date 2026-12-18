//! Compares the cost of one 60 Hz step on the CPU and on the GPU, for the
//! demo garments and finer versions of them.
//!
//! `cargo run -p drape-sim-gpu --release --example gpu_step_cost`

#[path = "../tests/support/mod.rs"]
mod support;

use std::time::Instant;

use drape_sim::{ClothSimulation, FabricPreset, SewnGarment, Sheet, SimulationSettings, mannequin, sleeveless_top};
use drape_sim_gpu::{GpuClothSimulation, VertexTarget};
use glam::Vec3;
use support::{LAYOUT, headless_gpu};

const STEPS: u32 = 120;
/// Steps run before timing, so shader compilation is not counted.
const WARM_UP: u32 = 5;
const FRAME: f32 = 1.0 / 60.0;
fn main() {
    let Some((adapter, device, queue)) = headless_gpu() else {
        eprintln!("no GPU adapter");
        return;
    };
    println!("{}", adapter.get_info().name);
    for segments in [48, 96, 160] {
        let cloth = Sheet::square(1.4, segments)
            .with_hole(0.08)
            .build(Vec3::new(0.0, 1.56, 0.0));
        let label = format!("poncho, {segments} segments");
        compare(&device, &queue, &label, &SewnGarment::seamless(cloth));
    }
    for spacing in [0.025, 0.015, 0.01] {
        let label = format!("top, {} mm triangles", spacing * 1000.0);
        compare(&device, &queue, &label, &sleeveless_top().sew(spacing));
    }
}

fn compare(device: &wgpu::Device, queue: &wgpu::Queue, label: &str, garment: &SewnGarment) {
    let simulate = || {
        ClothSimulation::for_garment(
            garment,
            FabricPreset::Cotton.fabric(),
            mannequin(),
            SimulationSettings::default(),
        )
    };
    let mut cpu = simulate();
    let mut on_gpu = on_gpu(device, queue, &simulate(), garment);
    for _ in 0..WARM_UP {
        on_gpu.step(FRAME);
    }
    let _ = on_gpu.read_positions();

    let cpu_ms = milliseconds_per_step(&mut cpu, |cpu| cpu.step(FRAME), |_| ());
    let gpu_ms = milliseconds_per_step(
        &mut on_gpu,
        |on_gpu| {
            on_gpu.step(FRAME);
            on_gpu.write_vertices();
        },
        |on_gpu| drop(on_gpu.read_positions()),
    );
    println!(
        "{label:<26} {:>6} particles  CPU {cpu_ms:>6.2} ms  GPU {gpu_ms:>5.2} ms per step  ({:.1}x)",
        cpu.particle_count(),
        cpu_ms / gpu_ms,
    );
}

/// Wall time per step over `STEPS` steps, `finish` waiting for the last.
fn milliseconds_per_step<S>(solver: &mut S, step: impl Fn(&mut S), finish: impl FnOnce(&mut S)) -> f64 {
    let start = Instant::now();
    for _ in 0..STEPS {
        step(solver);
    }
    finish(solver);
    start.elapsed().as_secs_f64() * 1000.0 / f64::from(STEPS)
}

fn on_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    simulation: &ClothSimulation,
    garment: &SewnGarment,
) -> GpuClothSimulation {
    let vertices = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("benchmark vertices"),
        size: (simulation.particle_count() * LAYOUT.stride as usize * size_of::<f32>()) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::VERTEX,
        mapped_at_creation: false,
    });
    let target = VertexTarget {
        buffer: &vertices,
        first_vertex: 0,
        layout: LAYOUT,
        indices: &garment.cloth.indices,
    };
    GpuClothSimulation::new(device, queue, simulation, target)
}
