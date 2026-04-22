struct Camera {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;

struct VertexIn {
    @location(0) local_pos: vec2<f32>,
    @location(1) instance_pos: vec2<f32>,
    @location(2) instance_radius: f32,
    @location(3) instance_color: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    let world = in.instance_pos + in.local_pos * in.instance_radius;
    out.clip = camera.view_proj * vec4<f32>(world, 0.0, 1.0);
    out.local = in.local_pos;
    out.color = in.instance_color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let d = length(in.local);
    if d > 1.0 {
        discard;
    }
    let edge = 1.0 - smoothstep(0.85, 1.0, d);
    return vec4<f32>(in.color.rgb, in.color.a * edge);
}
