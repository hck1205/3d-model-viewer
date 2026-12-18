// One group of constraints that share no particle: solved in one dispatch.
struct Batch {
    start: u32,
    count: u32,
    compliance: f32,
    _padding: u32,
}

@group(1) @binding(0) var<uniform> batch: Batch;
