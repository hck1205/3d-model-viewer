use drape_sim::SimulationParts;
use wgpu::util::DeviceExt;

use super::storage_buffer;
use crate::gpu_types::StepParams;

/// Per-particle state, rewritten every substep, and the step parameters.
#[derive(Debug)]
pub struct ParticleBuffers {
    pub params: wgpu::Buffer,
    /// xyz: position; w: inverse mass.
    pub positions: wgpu::Buffer,
    pub previous: wgpu::Buffer,
    pub velocities: wgpu::Buffer,
    /// Positions at the start of the current rest window.
    pub snapshot: wgpu::Buffer,
    initial: Vec<[f32; 4]>,
}

impl ParticleBuffers {
    pub fn new(device: &wgpu::Device, parts: &SimulationParts<'_>) -> Self {
        let initial: Vec<[f32; 4]> = parts
            .initial_positions
            .iter()
            .zip(parts.inverse_masses)
            .map(|(position, &inverse_mass)| position.extend(inverse_mass).to_array())
            .collect();
        let zeros = vec![[0.0f32; 4]; initial.len()];
        let copy = wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
        Self {
            params: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("cloth step params"),
                contents: bytemuck::bytes_of(&StepParams::default()),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            }),
            positions: storage_buffer(device, "cloth positions", &initial, copy),
            previous: storage_buffer(device, "cloth previous positions", &initial, copy),
            velocities: storage_buffer(device, "cloth velocities", &zeros, copy),
            snapshot: storage_buffer(device, "cloth rest snapshot", &initial, copy),
            initial,
        }
    }

    pub fn count(&self) -> u32 {
        self.initial.len() as u32
    }

    /// Size of the position buffer's meaningful part, in bytes.
    fn positions_size(&self) -> u64 {
        (self.initial.len() * size_of::<[f32; 4]>()) as u64
    }

    /// Keeps the current positions as the start of a rest window.
    pub fn record_snapshot(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.copy_buffer_to_buffer(&self.positions, 0, &self.snapshot, 0, self.positions_size());
    }

    /// Reads the positions back, waiting for the GPU.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_positions(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<glam::Vec3> {
        let size = self.positions_size();
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cloth positions readback"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("read positions"),
        });
        encoder.copy_buffer_to_buffer(&self.positions, 0, &readback, 0, size);
        queue.submit([encoder.finish()]);
        readback.map_async(wgpu::MapMode::Read, .., |result| result.expect("positions map"));
        device.poll(wgpu::PollType::wait_indefinitely()).expect("GPU finished");
        let bytes = readback.slice(..).get_mapped_range().expect("positions are mapped");
        let particles: &[[f32; 4]] = bytemuck::cast_slice(&bytes);
        particles.iter().map(|&[x, y, z, _]| glam::Vec3::new(x, y, z)).collect()
    }

    pub fn write_params(&self, queue: &wgpu::Queue, params: &StepParams) {
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(params));
    }

    /// Puts every particle back where it started, motionless.
    pub fn reset(&self, queue: &wgpu::Queue) {
        let initial = bytemuck::cast_slice(&self.initial);
        queue.write_buffer(&self.positions, 0, initial);
        queue.write_buffer(&self.previous, 0, initial);
        let zeros = vec![0u8; initial.len()];
        queue.write_buffer(&self.velocities, 0, &zeros);
    }
}
