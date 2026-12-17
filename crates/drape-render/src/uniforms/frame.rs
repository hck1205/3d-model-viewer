use bytemuck::{Pod, Zeroable};
use drape_core::camera::CameraView;
use wgpu::util::DeviceExt;

use crate::lighting::StudioLighting;
use crate::settings::RenderSettings;

/// Must match `MAX_LIGHTS` in `bindings.wgsl`.
pub const MAX_LIGHTS: usize = 4;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct GpuDirectionalLight {
    direction: [f32; 4],
    radiance: [f32; 4],
}

/// Per-frame data: camera and lighting.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct FrameUniforms {
    view_projection: [[f32; 4]; 4],
    eye_position: [f32; 4],
    sky_radiance: [f32; 4],
    ground_radiance: [f32; 4],
    lights: [GpuDirectionalLight; MAX_LIGHTS],
    exposure: f32,
    light_count: u32,
    _padding: [u32; 2],
}

impl FrameUniforms {
    pub fn new(camera: &CameraView, settings: &RenderSettings) -> Self {
        let lighting = &settings.lighting;
        Self {
            view_projection: camera.view_projection().to_cols_array_2d(),
            eye_position: camera.eye.extend(1.0).to_array(),
            sky_radiance: lighting.sky.extend(0.0).to_array(),
            ground_radiance: lighting.ground.extend(0.0).to_array(),
            lights: world_space_lights(lighting, camera),
            exposure: settings.exposure,
            light_count: lighting.lights.len().min(MAX_LIGHTS) as u32,
            _padding: [0; 2],
        }
    }
}

fn world_space_lights(lighting: &StudioLighting, camera: &CameraView) -> [GpuDirectionalLight; MAX_LIGHTS] {
    let mut lights = [GpuDirectionalLight::zeroed(); MAX_LIGHTS];
    for (slot, light) in lights.iter_mut().zip(&lighting.lights) {
        *slot = GpuDirectionalLight {
            direction: light.world_direction(&camera.view).extend(0.0).to_array(),
            radiance: light.radiance().extend(0.0).to_array(),
        };
    }
    lights
}

/// The frame uniform buffer and its bind group (group 0).
#[derive(Debug)]
pub struct FrameBindings {
    buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

impl FrameBindings {
    pub fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Self {
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("frame uniforms"),
            contents: bytemuck::bytes_of(&FrameUniforms::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame bind group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        Self { buffer, bind_group }
    }

    pub fn update(&self, queue: &wgpu::Queue, uniforms: &FrameUniforms) {
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(uniforms));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use drape_core::camera::{OrbitCamera, Projection};

    use crate::lighting::DirectionalLight;

    #[test]
    fn layout_matches_wgsl_size() {
        assert_eq!(size_of::<FrameUniforms>(), 256);
    }

    fn uniforms_with_lights(count: usize) -> FrameUniforms {
        let mut settings = RenderSettings::default();
        settings.lighting.lights = vec![
            DirectionalLight {
                direction_to_light: glam::Vec3::Z,
                color: glam::Vec3::ONE,
                intensity: 1.0,
            };
            count
        ];
        let camera = OrbitCamera::new(Projection::default()).view(1.0);
        FrameUniforms::new(&camera, &settings)
    }

    #[test]
    fn light_count_reports_the_configured_lights() {
        assert_eq!(uniforms_with_lights(2).light_count, 2);
    }

    #[test]
    fn lights_beyond_the_shader_limit_are_dropped() {
        assert_eq!(uniforms_with_lights(MAX_LIGHTS + 3).light_count, MAX_LIGHTS as u32);
    }
}
