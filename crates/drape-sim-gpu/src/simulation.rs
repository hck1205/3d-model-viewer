use drape_sim::{ClothSimulation, RestCheck, SimulationProgress, SimulationSettings};

use crate::VertexTarget;
use crate::buffers::{ConstraintBuffers, ParticleBuffers, SurfaceBuffers};
use crate::gpu_types::StepParams;
use crate::kernels::{BoundBuffers, Kernels};
use crate::measurements::{Measurements, Request};
use crate::seam_watch::SeamWatch;
use crate::steps_in_flight::StepsInFlight;

/// A [`ClothSimulation`] run by compute shaders.
///
/// It solves the same model with the same algorithm: every group of
/// independent constraints is one parallel dispatch, in the order the CPU
/// solver walks them. Positions stay on the GPU; [`write_vertices`] puts the
/// draped surface straight into the renderer's vertex buffer.
///
/// Rest and seam checks are reduced on the GPU and read back
/// asynchronously, so phase changes and stopping lag a frame or two.
///
/// [`write_vertices`]: Self::write_vertices
#[derive(Debug)]
pub struct GpuClothSimulation {
    device: wgpu::Device,
    queue: wgpu::Queue,
    particles: ParticleBuffers,
    kernels: Kernels,
    measurements: Measurements,
    steps_in_flight: StepsInFlight,
    settings: SimulationSettings,
    /// The step parameters that never change; each step fills in the rest.
    fixed_params: StepParams,
    progress: SimulationProgress,
    seams: SeamWatch,
}

impl GpuClothSimulation {
    /// Uploads `simulation`'s model, starting where it starts. Vertex `i`
    /// of `target` shows particle `i`.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        simulation: &ClothSimulation,
        target: VertexTarget<'_>,
    ) -> Self {
        let parts = simulation.parts();
        let settings = *parts.settings;
        let particles = ParticleBuffers::new(device, &parts);
        let constraints = ConstraintBuffers::new(device, &parts);
        let surface = SurfaceBuffers::new(device, &target, particles.count());
        let measurements = Measurements::new(device);
        // Bind groups keep the buffers they bind alive.
        let kernels = Kernels::new(
            device,
            BoundBuffers {
                particles: &particles,
                constraints: &constraints,
                surface: &surface,
                results: measurements.results(),
            },
        );
        Self {
            device: device.clone(),
            queue: queue.clone(),
            fixed_params: StepParams {
                thickness: settings.thickness,
                friction: parts.friction,
                particle_count: particles.count(),
                collider_count: constraints.collider_count,
                stitch_count: constraints.stitch_count,
                ..StepParams::default()
            },
            progress: SimulationProgress::new(&settings, !parts.stitches.is_empty()),
            seams: SeamWatch::default(),
            steps_in_flight: StepsInFlight::default(),
            settings,
            particles,
            kernels,
            measurements,
        }
    }

    /// Advances by `dt` seconds, split into the configured substeps.
    /// Does nothing once the cloth is at rest.
    pub fn step(&mut self, dt: f32) {
        self.collect_measurements();
        if self.is_at_rest() || dt <= 0.0 {
            return;
        }
        let substeps = self.settings.substeps.max(1);
        let params = self.step_params(dt / substeps as f32);
        self.particles.write_params(&self.queue, &params);

        let check_seams = self.seams.wants_check(self.is_sewing());
        let seams_closed = self.seams.closed();
        let rest_check = self.progress.finish_step(dt, &self.settings, || seams_closed);

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cloth step"),
        });
        self.kernels.record_substeps(&mut encoder, substeps);
        self.record_checks(&mut encoder, rest_check, check_seams);
        let submission = self.queue.submit([encoder.finish()]);
        self.measurements.submitted();
        self.steps_in_flight.submitted(&self.device, submission);
    }

    /// Writes the current positions and normals into the vertex target.
    pub fn write_vertices(&self) {
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cloth surface"),
        });
        self.kernels.record_surface(&mut encoder);
        self.queue.submit([encoder.finish()]);
    }

    /// Puts the cloth back where it started, motionless.
    pub fn reset(&mut self) {
        self.particles.reset(&self.queue);
        self.progress.reset();
        self.seams.reset();
        self.measurements.forget();
        self.steps_in_flight.clear();
    }

    /// True once the cloth has settled (or the time limit has passed).
    pub fn is_at_rest(&self) -> bool {
        self.progress.is_at_rest()
    }

    /// True while seams are still being drawn closed.
    pub fn is_sewing(&self) -> bool {
        self.progress.is_sewing()
    }

    pub fn particle_count(&self) -> usize {
        self.particles.count() as usize
    }

    /// Reads the positions back, waiting for the GPU. For tests and tools:
    /// a frame loop never needs to, and a web page cannot wait.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_positions(&self) -> Vec<glam::Vec3> {
        self.particles.read_positions(&self.device, &self.queue)
    }

    fn step_params(&self, dt: f32) -> StepParams {
        let forces = self.progress.forces(&self.settings);
        StepParams {
            gravity: forces.gravity.to_array(),
            dt,
            keep_velocity: (1.0 - forces.damping * dt).max(0.0),
            max_stitch_step: self.settings.seam_closing_speed * dt,
            ..self.fixed_params
        }
    }

    /// Applies the measurements that have come back.
    fn collect_measurements(&mut self) {
        // Native backends deliver map callbacks only when polled (the web
        // delivers them on its own). A failed poll just means no news yet.
        let _ = self.device.poll(wgpu::PollType::Poll);
        for (request, readings) in self.measurements.take_ready() {
            if let Some(seconds) = request.rest_window {
                self.progress.conclude_rest_window(readings.max_displacement, seconds);
            }
            if request.seam_gap {
                self.seams
                    .check_returned(readings.widest_seam_gap, self.settings.thickness);
            }
        }
    }

    /// Measures what the rest detector and the seam watch asked for, and
    /// keeps a rest snapshot when a window starts.
    fn record_checks(&mut self, encoder: &mut wgpu::CommandEncoder, rest_check: RestCheck, check_seams: bool) {
        let request = Request {
            rest_window: match rest_check {
                RestCheck::MeasureAndSnapshot { seconds } => Some(seconds),
                RestCheck::Continue | RestCheck::Snapshot => None,
            },
            seam_gap: check_seams,
        };
        if request.measures_anything() {
            self.measurements.clear(encoder);
            self.kernels.record_measurements(encoder, &request);
            self.measurements.copy_out(&self.device, encoder, request);
        }
        if check_seams {
            self.seams.check_sent();
        }
        if rest_check != RestCheck::Continue {
            self.particles.record_snapshot(encoder);
        }
    }
}
