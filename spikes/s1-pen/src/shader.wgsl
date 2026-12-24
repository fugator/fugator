struct Uniforms {
    size: vec2<f32>,
}

@group(0) @binding(0) var<uniform> u: Uniforms;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
}

// One instance is one point: x and y in pixels of the window, z the diameter in pixels.
@vertex
fn vs_main(@builtin(vertex_index) vi: u32, @location(0) point: vec3<f32>) -> VertexOut {
    let corner = vec2<f32>(f32(vi & 1u), f32((vi >> 1u) & 1u)) * 2.0 - 1.0;
    let px = point.xy + corner * point.z * 0.5;
    var out: VertexOut;
    out.position = vec4<f32>(px.x / u.size.x * 2.0 - 1.0, 1.0 - px.y / u.size.y * 2.0, 0.0, 1.0);
    out.corner = corner;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    if length(in.corner) > 1.0 {
        discard;
    }
    return vec4<f32>(1.0, 0.9, 0.6, 1.0);
}
