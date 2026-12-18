//! The GPU solver against the CPU solver it mirrors. Needs a GPU adapter;
//! without one each test reports that it was skipped and passes.

mod support;

use std::sync::OnceLock;

use drape_sim::{ClothSimulation, FabricPreset, SewnGarment, Sheet, SimulationSettings, mannequin, sleeveless_top};
use drape_sim_gpu::{GpuClothSimulation, VertexTarget};
use glam::Vec3;
use support::{LAYOUT, headless_gpu};

const FRAME: f32 = 1.0 / 60.0;

/// One device shared by every test: drivers can hang when several threads
/// create devices at the same time.
#[derive(Clone)]
struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Gpu {
    fn shared() -> Option<Self> {
        static SHARED: OnceLock<Option<Gpu>> = OnceLock::new();
        SHARED
            .get_or_init(|| headless_gpu().map(|(_, device, queue)| Self { device, queue }))
            .clone()
    }

    /// A vertex buffer for `vertex_count` vertices after `first_vertex`
    /// others, every word set to `fill`.
    fn vertex_buffer(&self, first_vertex: u32, vertex_count: usize, fill: f32) -> wgpu::Buffer {
        use wgpu::util::DeviceExt;
        let words = vec![fill; (first_vertex as usize + vertex_count) * LAYOUT.stride as usize];
        self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("test vertices"),
            contents: bytemuck::cast_slice(&words),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        })
    }

    fn read_words(&self, buffer: &wgpu::Buffer) -> Vec<f32> {
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test readback"),
            size: buffer.size(),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(buffer, 0, &readback, 0, buffer.size());
        self.queue.submit([encoder.finish()]);
        readback.map_async(wgpu::MapMode::Read, .., |result| result.expect("mapped"));
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("GPU finished");
        let bytes = readback.slice(..).get_mapped_range().expect("mapped");
        bytemuck::cast_slice(&bytes).to_vec()
    }

    /// The GPU twin of `simulation`, drawing into `buffer` from `first_vertex`.
    fn twin(
        &self,
        simulation: &ClothSimulation,
        garment: &SewnGarment,
        buffer: &wgpu::Buffer,
        first_vertex: u32,
    ) -> GpuClothSimulation {
        let target = VertexTarget {
            buffer,
            first_vertex,
            layout: LAYOUT,
            indices: &garment.cloth.indices,
        };
        GpuClothSimulation::new(&self.device, &self.queue, simulation, target)
    }
}

fn gpu_or_skip(test: &str) -> Option<Gpu> {
    let gpu = Gpu::shared();
    if gpu.is_none() {
        eprintln!("{test}: skipped, no GPU adapter");
    }
    gpu
}

fn poncho() -> SewnGarment {
    SewnGarment::seamless(Sheet::square(1.4, 24).with_hole(0.08).build(Vec3::new(0.0, 1.56, 0.0)))
}

fn simulate(garment: &SewnGarment) -> ClothSimulation {
    ClothSimulation::for_garment(
        garment,
        FabricPreset::Cotton.fabric(),
        mannequin(),
        SimulationSettings::default(),
    )
}

fn largest_difference(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}

fn centroid(points: &[Vec3]) -> Vec3 {
    points.iter().sum::<Vec3>() / points.len() as f32
}

/// Steps the CPU and GPU solvers side by side for `frames` frames and
/// returns both sets of particle positions (GPU first).
fn side_by_side(gpu: &Gpu, garment: &SewnGarment, frames: usize) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut cpu = simulate(garment);
    let buffer = gpu.vertex_buffer(0, cpu.particle_count(), 0.0);
    let mut twin = gpu.twin(&cpu, garment, &buffer, 0);
    for _ in 0..frames {
        cpu.step(FRAME);
        twin.step(FRAME);
    }
    (twin.read_positions(), cpu.positions().collect())
}

#[test]
fn free_fall_matches_the_cpu_solver() {
    let Some(gpu) = gpu_or_skip("free_fall_matches_the_cpu_solver") else {
        return;
    };
    // Before the poncho reaches the shoulders both solvers do the same
    // arithmetic in the same order: only float rounding may differ.
    let (on_gpu, on_cpu) = side_by_side(&gpu, &poncho(), 10);
    let difference = largest_difference(&on_gpu, &on_cpu);
    assert!(difference < 1e-4, "GPU and CPU differ by {difference} m");
}

#[test]
fn draping_lands_where_the_cpu_solver_lands() {
    let Some(gpu) = gpu_or_skip("draping_lands_where_the_cpu_solver_lands") else {
        return;
    };
    // Contact and folding amplify rounding chaotically: nudging the CPU's
    // starting positions by 1e-6 m alone moves its swinging poncho's centre
    // by about 2 cm. Particles part ways; the drape as a whole must agree.
    let (on_gpu, on_cpu) = side_by_side(&gpu, &poncho(), 240);
    let shift = centroid(&on_gpu).distance(centroid(&on_cpu));
    assert!(shift < 0.04, "the drapes' centres are {shift} m apart");
}

#[test]
fn sewing_matches_the_cpu_solver() {
    let Some(gpu) = gpu_or_skip("sewing_matches_the_cpu_solver") else {
        return;
    };
    // While seams close (before the asynchronous seam check can make the
    // two solvers change phase at different frames).
    let (on_gpu, on_cpu) = side_by_side(&gpu, &sleeveless_top().sew(0.03), 3);
    let difference = largest_difference(&on_gpu, &on_cpu);
    assert!(difference < 1e-3, "GPU and CPU differ by {difference} m");
}

#[test]
fn the_sewn_top_closes_and_settles() {
    let Some(gpu) = gpu_or_skip("the_sewn_top_closes_and_settles") else {
        return;
    };
    let garment = sleeveless_top().sew(0.03);
    let cpu = simulate(&garment);
    let buffer = gpu.vertex_buffer(0, cpu.particle_count(), 0.0);
    let mut twin = gpu.twin(&cpu, &garment, &buffer, 0);

    let mut seconds = 0.0;
    while !twin.is_at_rest() {
        twin.step(FRAME);
        seconds += FRAME;
    }
    assert!(!twin.is_sewing());
    assert!(seconds < SimulationSettings::default().max_duration, "never settled");
    let positions = twin.read_positions();
    let widest_gap = garment
        .stitches
        .iter()
        .map(|&[a, b]| positions[a as usize].distance(positions[b as usize]))
        .fold(0.0, f32::max);
    assert!(widest_gap < 0.01, "seam gap {widest_gap} m");
}

#[test]
fn vertices_are_written_in_place_with_smooth_normals() {
    let Some(gpu) = gpu_or_skip("vertices_are_written_in_place_with_smooth_normals") else {
        return;
    };
    const FIRST: u32 = 2;
    const UNTOUCHED: f32 = -7.0;
    let garment = poncho();
    let mut cpu = simulate(&garment);
    let buffer = gpu.vertex_buffer(FIRST, cpu.particle_count(), UNTOUCHED);
    let mut twin = gpu.twin(&cpu, &garment, &buffer, FIRST);
    for _ in 0..10 {
        cpu.step(FRAME);
        twin.step(FRAME);
    }
    twin.write_vertices();

    let words = gpu.read_words(&buffer);
    let stride = LAYOUT.stride as usize;
    let (before, cloth) = words.split_at(FIRST as usize * stride);
    assert!(
        before.iter().all(|&word| word == UNTOUCHED),
        "vertices before the cloth changed"
    );

    let positions = twin.read_positions();
    let normals = smooth_normals(&positions, &garment.cloth.indices);
    for (index, vertex) in cloth.chunks_exact(stride).enumerate() {
        let position = Vec3::from_slice(&vertex[0..3]);
        let normal = Vec3::from_slice(&vertex[3..6]);
        assert_eq!(position, positions[index]);
        assert!(
            normal.abs_diff_eq(normals[index], 1e-4),
            "{normal} vs {}",
            normals[index]
        );
        assert_eq!(&vertex[6..8], [UNTOUCHED; 2], "uv must be left alone");
    }
}

#[test]
fn reset_puts_the_cloth_back() {
    let Some(gpu) = gpu_or_skip("reset_puts_the_cloth_back") else {
        return;
    };
    let garment = poncho();
    let cpu = simulate(&garment);
    let buffer = gpu.vertex_buffer(0, cpu.particle_count(), 0.0);
    let mut twin = gpu.twin(&cpu, &garment, &buffer, 0);
    for _ in 0..20 {
        twin.step(FRAME);
    }
    twin.reset();
    assert_eq!(
        largest_difference(&twin.read_positions(), &cpu.positions().collect::<Vec<_>>()),
        0.0
    );
    assert!(!twin.is_at_rest());
}

/// Area-weighted vertex normals, as the renderer computes them on the CPU.
fn smooth_normals(positions: &[Vec3], indices: &[u32]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; positions.len()];
    for triangle in indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|index| index as usize);
        let face = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        for corner in [a, b, c] {
            normals[corner] += face;
        }
    }
    normals
        .into_iter()
        .map(|normal| normal.try_normalize().unwrap_or(Vec3::Y))
        .collect()
}
