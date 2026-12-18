//! Data as the shaders see it: each type matches a WGSL struct byte for byte.

use bytemuck::{Pod, Zeroable};
use drape_sim::{Collider, Link};

/// `StepParams` in `common.wgsl`: everything that is fixed for one step.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Pod, Zeroable)]
pub struct StepParams {
    pub gravity: [f32; 3],
    pub dt: f32,
    pub keep_velocity: f32,
    pub thickness: f32,
    pub friction: f32,
    pub max_stitch_step: f32,
    pub particle_count: u32,
    pub collider_count: u32,
    pub stitch_count: u32,
    pub _padding: u32,
}

/// `Batch` in `batch.wgsl`: one group of independent constraints.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Batch {
    pub start: u32,
    pub count: u32,
    pub compliance: f32,
    pub _padding: u32,
}

/// `Link` in `links.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct GpuLink {
    pub a: u32,
    pub b: u32,
    pub rest_length: f32,
}

impl From<&Link> for GpuLink {
    fn from(link: &Link) -> Self {
        Self {
            a: link.a,
            b: link.b,
            rest_length: link.rest_length,
        }
    }
}

/// `Collider` in `contacts.wgsl`: two vectors and a kind tag.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct GpuCollider {
    pub a: [f32; 4],
    pub b: [f32; 4],
}

impl GpuCollider {
    const SPHERE: f32 = 0.0;
    const CAPSULE: f32 = 1.0;
    const PLANE: f32 = 2.0;
}

impl From<&Collider> for GpuCollider {
    fn from(collider: &Collider) -> Self {
        match *collider {
            Collider::Sphere { center, radius } => Self {
                a: center.extend(radius).to_array(),
                b: [0.0, 0.0, 0.0, Self::SPHERE],
            },
            Collider::Capsule { start, end, radius } => Self {
                a: start.extend(radius).to_array(),
                b: end.extend(Self::CAPSULE).to_array(),
            },
            Collider::Plane { normal, offset } => Self {
                a: normal.extend(offset).to_array(),
                b: [0.0, 0.0, 0.0, Self::PLANE],
            },
        }
    }
}

/// `SurfaceTarget` in `surface.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct SurfaceParams {
    pub first_vertex: u32,
    pub vertex_count: u32,
    pub stride: u32,
    pub position_offset: u32,
    pub normal_offset: u32,
    pub _padding: [u32; 3],
}

#[cfg(test)]
mod tests {
    use glam::Vec3A;

    use super::*;

    #[test]
    fn sizes_match_the_wgsl_structs() {
        assert_eq!(size_of::<StepParams>(), 48);
        assert_eq!(size_of::<Batch>(), 16);
        assert_eq!(size_of::<GpuLink>(), 12);
        assert_eq!(size_of::<GpuCollider>(), 32);
        assert_eq!(size_of::<SurfaceParams>(), 32);
    }

    #[test]
    fn capsules_carry_both_ends_and_their_kind() {
        let capsule = Collider::Capsule {
            start: Vec3A::ZERO,
            end: Vec3A::Y,
            radius: 0.5,
        };
        let gpu = GpuCollider::from(&capsule);
        assert_eq!(gpu.a, [0.0, 0.0, 0.0, 0.5]);
        assert_eq!(gpu.b, [0.0, 1.0, 0.0, GpuCollider::CAPSULE]);
    }

    #[test]
    fn planes_carry_normal_and_offset() {
        let gpu = GpuCollider::from(&Collider::floor());
        assert_eq!(gpu.a, [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(gpu.b[3], GpuCollider::PLANE);
    }
}
