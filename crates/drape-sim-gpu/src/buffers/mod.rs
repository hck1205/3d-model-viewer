//! GPU buffers, by how often they change: the constraint model and surface
//! data never do, particle state every substep.

mod constraints;
mod particles;
mod surface;

pub use constraints::{ConstraintBuffers, Dispatch};
pub use particles::ParticleBuffers;
pub use surface::SurfaceBuffers;

use bytemuck::Pod;
use wgpu::util::DeviceExt;

/// Threads per workgroup; `WORKGROUP_SIZE` in `common.wgsl`.
pub const WORKGROUP_SIZE: u32 = 64;

/// Workgroups needed for one thread per item.
pub fn workgroups_for(items: u32) -> u32 {
    items.div_ceil(WORKGROUP_SIZE)
}

/// A storage buffer holding `contents`. Bindings may not be empty, so an
/// empty slice still gets a small buffer (shaders never read past the
/// counts they are given).
fn storage_buffer<T: Pod>(
    device: &wgpu::Device,
    label: &str,
    contents: &[T],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    const MIN_SIZE: usize = 16;
    let mut bytes = bytemuck::cast_slice::<T, u8>(contents).to_vec();
    if bytes.len() < MIN_SIZE {
        bytes.resize(MIN_SIZE, 0);
    }
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: &bytes,
        usage: wgpu::BufferUsages::STORAGE | usage,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workgroups_cover_every_item() {
        assert_eq!(workgroups_for(0), 0);
        assert_eq!(workgroups_for(1), 1);
        assert_eq!(workgroups_for(64), 1);
        assert_eq!(workgroups_for(65), 2);
    }
}
