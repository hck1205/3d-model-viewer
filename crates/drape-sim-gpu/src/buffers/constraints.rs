use std::ops::Range;

use drape_sim::SimulationParts;
use wgpu::util::DeviceExt;

use super::{storage_buffer, workgroups_for};
use crate::gpu_types::{Batch, GpuCollider, GpuLink};

/// One dispatch of a constraint kernel: which batch, and how many workgroups.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dispatch {
    /// Dynamic offset of the batch in [`ConstraintBuffers::batches`], in bytes.
    pub batch_offset: u32,
    pub workgroups: u32,
}

/// The constraint model, uploaded once: links, stitches and colliders, plus
/// one uniform [`Batch`] per group of independent constraints.
#[derive(Debug)]
pub struct ConstraintBuffers {
    /// Stretch links, then bending links.
    pub links: wgpu::Buffer,
    pub stitch_pairs: wgpu::Buffer,
    pub colliders: wgpu::Buffer,
    /// Batches at `min_uniform_buffer_offset_alignment` intervals.
    pub batches: wgpu::Buffer,
    pub stretch: Vec<Dispatch>,
    pub bending: Vec<Dispatch>,
    pub stitches: Vec<Dispatch>,
    pub collider_count: u32,
    pub stitch_count: u32,
}

impl ConstraintBuffers {
    pub fn new(device: &wgpu::Device, parts: &SimulationParts<'_>) -> Self {
        let links: Vec<GpuLink> = parts
            .stretch
            .links()
            .iter()
            .chain(parts.bending.links())
            .map(GpuLink::from)
            .collect();
        let colliders: Vec<GpuCollider> = parts.body.colliders.iter().map(GpuCollider::from).collect();
        let stitch_pairs = parts.stitches.pairs();

        let mut batches = BatchList::new(device.limits().min_uniform_buffer_offset_alignment);
        let stretch = batches.add(parts.stretch.groups(), 0, parts.stretch.compliance());
        let bending = batches.add(
            parts.bending.groups(),
            parts.stretch.len() as u32,
            parts.bending.compliance(),
        );
        let stitches = batches.add(parts.stitches.groups(), 0, 0.0);

        Self {
            links: storage_buffer(device, "cloth links", &links, wgpu::BufferUsages::empty()),
            stitch_pairs: storage_buffer(device, "cloth stitches", stitch_pairs, wgpu::BufferUsages::empty()),
            colliders: storage_buffer(device, "body colliders", &colliders, wgpu::BufferUsages::empty()),
            batches: batches.upload(device),
            stretch,
            bending,
            stitches,
            collider_count: colliders.len() as u32,
            stitch_count: stitch_pairs.len() as u32,
        }
    }
}

/// Batches laid out for dynamic uniform offsets.
struct BatchList {
    stride: usize,
    bytes: Vec<u8>,
}

impl BatchList {
    fn new(alignment: u32) -> Self {
        Self {
            stride: size_of::<Batch>().next_multiple_of(alignment as usize),
            bytes: Vec::new(),
        }
    }

    /// Adds one batch per group (spans offset by `first`) and returns their dispatches.
    fn add(&mut self, groups: &[Range<u32>], first: u32, compliance: f32) -> Vec<Dispatch> {
        groups
            .iter()
            .map(|group| {
                let batch = Batch {
                    start: first + group.start,
                    count: group.len() as u32,
                    compliance,
                    _padding: 0,
                };
                let batch_offset = self.bytes.len() as u32;
                self.bytes.extend_from_slice(bytemuck::bytes_of(&batch));
                self.bytes.resize(self.bytes.len().next_multiple_of(self.stride), 0);
                Dispatch {
                    batch_offset,
                    workgroups: workgroups_for(batch.count),
                }
            })
            .collect()
    }

    fn upload(mut self, device: &wgpu::Device) -> wgpu::Buffer {
        if self.bytes.is_empty() {
            self.bytes.resize(self.stride, 0);
        }
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("cloth constraint batches"),
            contents: &self.bytes,
            usage: wgpu::BufferUsages::UNIFORM,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batches_sit_at_aligned_offsets_and_carry_their_span() {
        let mut list = BatchList::new(256);
        let dispatches = list.add(&[0..100, 100..130], 10, 0.5);
        assert_eq!(
            dispatches[0],
            Dispatch {
                batch_offset: 0,
                workgroups: 2
            }
        );
        assert_eq!(
            dispatches[1],
            Dispatch {
                batch_offset: 256,
                workgroups: 1
            }
        );
        let second: &Batch = bytemuck::from_bytes(&list.bytes[256..256 + size_of::<Batch>()]);
        assert_eq!((second.start, second.count, second.compliance), (110, 30, 0.5));
    }
}
