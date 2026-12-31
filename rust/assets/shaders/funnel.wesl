// The tornado as one dense, turning cloud: marched through step by step, with soft torn edges and no dust.
import bevy_pbr::prepass::utils::prepass_depth;
import bevy_pbr::render::{mesh_view_bindings::view, view_transformations::position_world_to_clip};
struct Look { gnd_top: vec4<f32>, shape: vec4<f32>, form: vec4<f32>, sun: vec4<f32>, state: vec4<f32>, light: vec4<f32>, flash: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> u: Look;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var noise_t: texture_3d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var noise_s: sampler;
struct Out { @builtin(position) clip: vec4<f32>, @location(0) p: vec3<f32> }
struct Frag { @location(0) color: vec4<f32>, @builtin(frag_depth) depth: f32 }
const TOP: f32 = 415.0;
const HIGH: f32 = 372.0;
fn n2(p: vec3<f32>) -> vec2<f32> { return textureSampleLevel(noise_t, noise_s, p, 0.0).rg; }
fn axis(k: f32) -> vec2<f32> { let t = u.state.w; let b = u.shape.w * k * (1.0 - k) * 4.0; return mix(u.gnd_top.xy, u.gnd_top.zw, k * k * (3.0 - 2.0 * k)) + b * vec2(sin(k * 5.2 + t * 0.22 + 0.9), cos(k * 3.9 - t * 0.17)); }
fn size() -> vec3<f32> { let r = max(u.shape.x, u.shape.y) * 1.25 + u.shape.w * 1.1 + 170.0; return vec3(abs(u.gnd_top.x - u.gnd_top.z) * 0.5 + r, HIGH * 0.5, abs(u.gnd_top.y - u.gnd_top.w) * 0.5 + r); }
fn middle() -> vec3<f32> { return vec3((u.gnd_top.xy + u.gnd_top.zw) * 0.5, HIGH * 0.5 - 2.0).xzy; }

@vertex
fn vertex(@location(0) v: vec3<f32>) -> Out { var o: Out; o.p = middle() + v * 2.0 * size(); o.clip = position_world_to_clip(o.p); return o; }

// distance to the wall before it is roughened, and the radius here
fn wall(p: vec3<f32>) -> vec3<f32> {
    let k = clamp(p.y / TOP, 0.0, 1.0); let q = p.xz - axis(k);
    // the funnel widens smoothly into the cloud above it
    var r = mix(u.shape.x, u.shape.y, pow(k, u.shape.z)) + (26.0 + u.shape.y * 0.30) * exp((p.y - 318.0) / 34.0);
    let cut = (1.0 - u.state.x) * 330.0; let tip = clamp((p.y - cut) / (40.0 + 0.45 * cut), 0.0, 1.0);
    if cut > 4.0 { r *= sqrt(tip); }
    var d = length(q) - r; if cut > 4.0 { d = max(d, cut - p.y); }
    return vec3(d, r, k);
}
fn turned(p: vec3<f32>, r: f32) -> vec3<f32> {
    let a = u.state.w * clamp(48.0 / (u.shape.x + u.shape.y * 0.3 + 14.0), 0.20, 1.5) + p.y * 0.006; let c = cos(a); let s = sin(a);
    let q = p.xz - axis(clamp(p.y / TOP, 0.0, 1.0)); return vec3(c * q.x + s * q.y, p.y - u.state.w * 5.0, c * q.y - s * q.x);
}
// big soft bulges first, then torn wisps
fn rough(p: vec3<f32>, r: f32) -> vec2<f32> {
    let t = turned(p, r); let ragged = u.form.x; let amp = min(r * 0.34, 9.0 + r * 0.10) * (0.35 + ragged * 1.6);
    let a = n2(t * vec3(1.0, 0.45, 1.0) / (r * 5.0 + 110.0)); let b = n2(t.zxy / 118.0 + 0.4);
    return vec2((a.x - 0.5) * amp * 1.5 + (a.y - 0.5) * amp * 0.8 + (b.y - 0.5) * min(r * 0.16, 9.0), b.x);
}

// how far the solid world is along this ray
fn seen(clip: vec4<f32>, rd: vec3<f32>) -> f32 {
    var d = 1e6;
    @if(DEPTH_PREPASS) { let z = prepass_depth(clip, 0u); if z > 0.0 { d = view.clip_from_view[3][2] / z / max(dot(rd, -view.world_from_view[2].xyz), 0.05); } }
    return d;
}
@fragment
fn fragment(in: Out) -> Frag {
    let ro = view.world_position; let rd = normalize(in.p - ro); let inv = 1.0 / (rd + vec3(1e-6)); let h = size();
    let a = (middle() - h - ro) * inv; let b = (middle() + h - ro) * inv; let lo = min(a, b); let hi = max(a, b);
    var t = max(max(lo.x, max(lo.y, lo.z)), 0.3 + u.form.y * 14.0); var end = min(hi.x, min(hi.y, hi.z)); let far = seen(in.clip, rd); end = min(end, far);
    let within = u.form.y;
    if end <= t && u.form.y < 0.01 { discard; }
    let jit = fract(sin(dot(in.clip.xy, vec2(12.9898, 78.233)) + fract(u.state.w) * 7.0) * 43758.5);
    var tr = 1.0; var col = vec3(0.0); var hit = -1.0; let sun = u.sun.xyz; 
    if within > 0.01 { hit = 0.5; }
    for (var i = 0; i < 110; i++) {
        if t > end || tr < 0.012 + within * 0.03 || f32(i) > 110.0 - 80.0 * within { break; }
        let p = ro + rd * t; let w = wall(p); let reach = min(w.y * 0.5, 55.0) + 9.0;
        if w.x > reach { t += max((w.x - reach) * 0.72, 2.0); continue; }
        let r = rough(p, w.y); let d = w.x - r.x; let soft = 2.2 + min(w.y * 0.09, 10.0);
        if d > 0.0 { t += max(d * 0.55, 0.9 + t * 0.0012) * (0.75 + 0.5 * jit); continue; }
        // thick inside, thinning out over the last few metres and up into the cloud base
        let fade = 1.0 - smoothstep(262.0, 366.0, p.y + 34.0 * (r.y - 0.5));
        let dense = smoothstep(0.0, soft, -d) * fade * 0.9 / soft * mix(1.0, smoothstep(14.0, 70.0, t) * 0.35, within); let st = max(soft * 0.45, 1.2 + t * 0.0012) * (1.0 + within * 1.6); let al = 1.0 - exp(-dense * st);
        if al > 0.001 {
            // which way this bit of cloud faces, from how the wall changes around it
            let q = p.xz - axis(w.z); let out = normalize(vec3(q.x, 0.0, q.y) + vec3(1e-4)); let e = 5.0 + w.y * 0.12; let side = vec3(-out.z, 0.0, out.x);
            let ds = rough(p + side * e, w.y).x - r.x; let du = rough(p + vec3(0.0, e, 0.0), w.y).x - r.x; let lean = (w.y - wall(p + vec3(0.0, e, 0.0)).y) / e;
            let n = normalize(out + vec3(0.0, lean * 0.8, 0.0) - (side * ds + vec3(0.0, du, 0.0)) / e * 0.9);
            let lit = dot(n, sun) * 0.5 + 0.5; let crease = clamp(1.0 + r.x / (w.y * 0.30 + 5.0), 0.78, 1.10);
            let high = smoothstep(150.0, 330.0, p.y);
            var c = mix(vec3(0.092, 0.108, 0.119), vec3(0.052, 0.068, 0.076), high) * (0.72 + 0.28 * n.y) + mix(vec3(0.215, 0.198, 0.174), vec3(0.060, 0.056, 0.050), high) * lit * lit * lit;
            c *= crease * (0.86 + 0.28 * r.y);
            col += tr * al * c; tr *= 1.0 - al; if hit < 0.0 && tr < 0.75 { hit = t; }
        }
        t += st * (0.8 + 0.4 * jit);
    }
    let alpha = 1.0 - tr; if alpha < 0.01 { discard; }
    if hit < 0.0 { hit = min(t, end); }
    // distance haze
    col = mix(col, vec3(0.42, 0.47, 0.46) * alpha, 1.0 - exp(-hit * 0.00006));
    let cp = position_world_to_clip(ro + rd * hit);
    var o: Frag; o.depth = clamp(cp.z / cp.w, 0.0, 1.0);
    o.color = vec4(col * u.light.rgb * u.light.w * view.exposure + col * u.flash.w * vec3(1.6, 1.9, 2.6), alpha);
    return o;
}
