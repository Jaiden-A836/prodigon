// Software-renderer look: affine texturing, vertex jitter, baked vertex light.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;

struct RetroParams {
    tint: vec4<f32>,
    glow: vec4<f32>,
    // Snap grid cell in target pixels; zero disables jitter.
    jitter: f32,
    desaturate: f32,
    brightness: f32,
    // Time of the liquid ripple; zero leaves the texture still.
    warp: f32,
    // Torchlight scaled by vertex alpha; w is zero off level geometry.
    torch: vec4<f32>,
    // Pairs of position with radius and colour.
    lights: array<vec4<f32>, 8>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: RetroParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var base_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var base_sampler: sampler;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(5) color: vec4<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    // Screen-space interpolation without perspective division is affine mapping.
    @location(0) @interpolate(linear) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) world: vec3<f32>,
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    var clip = position_world_to_clip(world.xyz);
    if (params.jitter > 0.0 && clip.w > 0.0) {
        let half = view.viewport.zw * 0.5 / params.jitter;
        let snapped = floor(clip.xy / clip.w * half + vec2(0.5)) / half;
        clip = vec4(snapped * clip.w, clip.z, clip.w);
    }
    out.position = clip;
    out.uv = vertex.uv;
    out.color = vertex.color;
    out.world = world.xyz;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var uv = in.uv;
    if (params.warp > 0.0) {
        uv += vec2(sin(uv.y * 6.283 + params.warp * 1.7), sin(uv.x * 6.283 + params.warp * 1.3)) * 0.07;
    }
    let texel = textureSample(base_texture, base_sampler, uv);
    if (texel.a < 0.5) {
        discard;
    }
    var light = in.color.rgb + params.torch.rgb * in.color.a * params.torch.w;
    for (var i = 0; i < 4; i += 1) {
        let at = params.lights[i * 2];
        if (at.w > 0.0) {
            let reach = max(1.0 - distance(in.world, at.xyz) / at.w, 0.0);
            light += params.lights[i * 2 + 1].rgb * reach * reach;
        }
    }
    var color = texel.rgb * light * params.tint.rgb * params.brightness + params.glow.rgb;
    let luma = dot(color, vec3(0.299, 0.587, 0.114));
    color = mix(color, vec3(luma * 0.65), params.desaturate);
    // Compress the tone ramp into a few steps, as a palette would.
    let stepped = floor(sqrt(max(color, vec3(0.0))) * 32.0 + vec3(0.5)) / 32.0;
    return vec4(stepped * stepped, params.tint.a);
}
