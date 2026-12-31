import bevy_pbr::render::{mesh_view_bindings::view, view_transformations::position_world_to_clip};
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var pano_a: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var pano_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var pano_b: texture_2d<f32>;
struct Light { tint: vec4<f32>, flash: vec4<f32>, sun: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<uniform> light: Light;
fn hash(p: vec3<f32>) -> f32 { var q = fract(p * 0.1031); q += dot(q, q.zyx + 31.32); return fract((q.x + q.y) * q.z); }
struct Vertex { @location(0) position: vec3<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) dir: vec3<f32> }
@vertex
fn vertex(v: Vertex) -> Out {
    // always centred on the camera, so it is never reached
    return Out(position_world_to_clip(view.world_position + v.position * 8000.0), v.position);
}
@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let d = normalize(in.dir);
    let uv = vec2(atan2(d.z, d.x) / 6.2831853 + 0.5, sqrt(clamp((asin(clamp(d.y, -1.0, 1.0)) + 0.05) / 1.6208, 0.0, 1.0)));
    let c = mix(textureSampleLevel(pano_a, pano_s, uv, 0.0), textureSampleLevel(pano_b, pano_s, uv, 0.0), look.x);
    var l = c.rgb * light.tint.rgb * look.y * view.exposure;
    // lightning lights the cloud from inside
    if light.flash.w > 0.001 {
        let a = dot(d, normalize(light.flash.xyz)); let cover = dot(c.rgb, vec3(0.333)) * 3.0;
        l += vec3(0.62, 0.72, 1.0) * light.flash.w * c.a * (exp((a - 1.0) * 14.0) * 1.5 + 0.10) * (0.25 + cover);
    }
    // stars and the moon in the gaps
    let night = light.sun.w;
    if night > 0.02 && d.y > 0.0 {
        let q = d * 260.0; let cell = floor(q); let h = hash(cell); let at = fract(q) - 0.5;
        let star = step(0.9925, h) * smoothstep(0.42, 0.05, length(at)) * (0.25 + 1.2 * fract(h * 713.0)) * smoothstep(0.0, 0.25, d.y);
        l += star * night * night * (1.0 - c.a) * mix(vec3(1.0, 0.85, 0.7), vec3(0.75, 0.85, 1.0), fract(h * 97.0));
        let m = acos(clamp(dot(d, light.sun.xyz), -1.0, 1.0));
        l += (1.0 - c.a) * night * vec3(0.92, 0.95, 1.0) * (1.6 * smoothstep(0.0105, 0.0095, m) + 0.10 * exp(-m * 26.0));
    }
    return vec4(l, c.a);
}
