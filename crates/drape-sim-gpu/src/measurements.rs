use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

/// What one readback was asked to measure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Request {
    /// The rest window (in seconds) whose displacement was measured, if any.
    pub rest_window: Option<f32>,
    pub seam_gap: bool,
}

impl Request {
    pub fn measures_anything(&self) -> bool {
        self.rest_window.is_some() || self.seam_gap
    }
}

/// Values read back from the GPU, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readings {
    pub max_displacement: f32,
    pub widest_seam_gap: f32,
}

/// GPU reductions brought back to the CPU without stalling.
///
/// A WebGPU page cannot wait for the GPU, so each measurement is copied to
/// its own small buffer and mapped asynchronously; results come back a frame
/// or two later, in order. Buffers are recycled once read.
#[derive(Debug)]
pub struct Measurements {
    /// Where the measure kernels accumulate (two atomic maxima).
    results: wgpu::Buffer,
    idle: Vec<wgpu::Buffer>,
    in_flight: VecDeque<Readback>,
    /// Bumped on reset, so readbacks of an earlier run are ignored.
    generation: u32,
}

#[derive(Debug)]
struct Readback {
    buffer: wgpu::Buffer,
    request: Request,
    generation: u32,
    /// Set once mapping has started.
    mapping: Option<MapSignal>,
}

/// How a buffer mapping is going, written by its callback, which may run on
/// another thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum MapState {
    Pending = 0,
    Mapped = 1,
    Failed = 2,
}

/// A [`MapState`] shared with the map callback; starts out pending.
#[derive(Debug, Clone, Default)]
struct MapSignal(Arc<AtomicU8>);

impl MapSignal {
    fn set(&self, state: MapState) {
        self.0.store(state as u8, Ordering::Release);
    }

    fn get(&self) -> MapState {
        match self.0.load(Ordering::Acquire) {
            0 => MapState::Pending,
            1 => MapState::Mapped,
            _ => MapState::Failed,
        }
    }
}

const RESULTS_SIZE: u64 = 2 * size_of::<u32>() as u64;

impl Measurements {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            results: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("cloth measurements"),
                size: RESULTS_SIZE,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            idle: Vec::new(),
            in_flight: VecDeque::new(),
            generation: 0,
        }
    }

    pub fn results(&self) -> &wgpu::Buffer {
        &self.results
    }

    /// Zeroes the results before the measure kernels run.
    pub fn clear(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.clear_buffer(&self.results, 0, None);
    }

    /// Copies the results out for reading once the commands have run.
    pub fn copy_out(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, request: Request) {
        let buffer = self.idle.pop().unwrap_or_else(|| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("cloth measurement readback"),
                size: RESULTS_SIZE,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        encoder.copy_buffer_to_buffer(&self.results, 0, &buffer, 0, RESULTS_SIZE);
        self.in_flight.push_back(Readback {
            buffer,
            request,
            generation: self.generation,
            mapping: None,
        });
    }

    /// Starts mapping what was copied out; call after submitting the commands.
    pub fn submitted(&mut self) {
        for readback in self.in_flight.iter_mut().filter(|readback| readback.mapping.is_none()) {
            let signal = MapSignal::default();
            let callback_signal = signal.clone();
            readback.buffer.map_async(wgpu::MapMode::Read, .., move |result| {
                callback_signal.set(if result.is_ok() {
                    MapState::Mapped
                } else {
                    MapState::Failed
                });
            });
            readback.mapping = Some(signal);
        }
    }

    /// Measurements that have arrived since the last call, oldest first.
    pub fn take_ready(&mut self) -> Vec<(Request, Readings)> {
        let mut ready = Vec::new();
        while let Some(readback) = self.in_flight.front() {
            let state = readback.mapping.as_ref().map_or(MapState::Pending, MapSignal::get);
            if state == MapState::Pending {
                break;
            }
            let readback = self.in_flight.pop_front().expect("front exists");
            if state == MapState::Mapped {
                let readings = read(&readback.buffer);
                readback.buffer.unmap();
                if readback.generation == self.generation {
                    ready.push((readback.request, readings));
                }
            }
            self.idle.push(readback.buffer);
        }
        ready
    }

    /// Ignores every measurement still on its way (after a reset).
    pub fn forget(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }
}

fn read(buffer: &wgpu::Buffer) -> Readings {
    let bytes = buffer.slice(..).get_mapped_range().expect("readback is mapped");
    let [max_displacement, widest_seam_gap]: [f32; 2] = *bytemuck::from_bytes(&bytes);
    Readings {
        max_displacement,
        widest_seam_gap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signal_starts_pending_and_reports_what_was_set() {
        let signal = MapSignal::default();
        assert_eq!(signal.get(), MapState::Pending);
        for state in [MapState::Mapped, MapState::Failed] {
            signal.clone().set(state);
            assert_eq!(signal.get(), state);
        }
    }
}
