struct Camera {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;

struct VertexIn {
    // local_pos.x is the perpendicular axis in [-0.5, 0.5];
    // local_pos.y is the along axis in [0, 1] (0 = source, 1 = target).
    @location(0) local_pos: vec2<f32>,
    @location(1) source: vec2<f32>,
    @location(2) target: vec2<f32>,
    @location(3) color: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
};

// Edge thickness in world units. At zoom = 1.0 this is roughly pixels.
// TODO(milestone 4+): expose per-edge width; for now keep a single constant.
const EDGE_WIDTH: f32 = 2.0;

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    let along = in.target - in.source;
    let len = length(along);
    var dir: vec2<f32>;
    if (len > 0.0) {
        dir = along / len;
    } else {
        dir = vec2<f32>(1.0, 0.0);
    }
    let perp = vec2<f32>(-dir.y, dir.x);

    let world = in.source
        + dir  * (in.local_pos.y * len)
        + perp * (in.local_pos.x * EDGE_WIDTH);

    var out: VertexOut;
    out.clip = camera.view_proj * vec4<f32>(world, 0.0, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return in.color;
}
