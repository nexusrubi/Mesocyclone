import bevy_pbr::render::{mesh_view_bindings::view, view_transformations::position_world_to_clip};
// the solid inside of the tornado and of its debris cloud, shaded like dense turning cloud
struct Look { gnd_top: vec4<f32>, shape: vec4<f32>, look: vec4<f32>, form: vec4<f32>, sun: vec4<f32>, state: vec4<f32>, light: vec4<f32>, flash: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> u: Look;
struct Out { @builtin(position) clip: vec4<f32>, @location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) q: vec3<f32>, @location(3) dirt: f32 }
const CL: vec3<f32> = vec3(0.070, 0.080, 0.084);
const TOP: f32 = 415.0;
fn axis(k: f32, t: f32) -> vec2<f32> { let b = u.shape.w * k * (1.0 - k) * 4.0; return mix(u.gnd_top.xy, u.gnd_top.zw, k * k * (3.0 - 2.0 * k)) + b * vec2(sin(k * 5.2 + t * 0.22 + 0.9), cos(k * 3.9 - t * 0.17)); }
fn rad(k: f32) -> f32 { return mix(u.shape.x, u.shape.y, pow(k, u.shape.z)) + (u.shape.y * 0.10 + 16.0) * pow(smoothstep(0.74, 1.0, k), 2.0); }

fn hash(p: vec3<f32>) -> f32 { var q = fract(p * 0.1031); q += dot(q, q.zyx + 31.32); return fract((q.x + q.y) * q.z); }
fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let s = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), s.x), mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), s.x), s.y);
    let b = mix(mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), s.x), mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0, 1.0, 1.0)), s.x), s.y);
    return mix(a, b, s.z);
}
fn fbm(p: vec3<f32>) -> f32 { return noise(p) * 0.52 + noise(p * 2.1 + 7.0) * 0.26 + noise(p * 4.3 + 3.0) * 0.14 + noise(p * 8.9) * 0.08; }
// lumps ride round with the wind and climb
fn place(a: f32, k: f32, part: f32) -> vec4<f32> {
    let time = u.state.w; let cut = 1.0 - u.state.x;
    if part < 0.5 {
        let r0 = rad(k); let turn = a - time * clamp(75.0 / (u.shape.x + u.shape.y * 0.3 + 14.0), 0.42, 3.0) - k * 5.0;
        let l = fbm(vec3(cos(turn) * 2.2, k * 9.0 - time * 0.12, sin(turn) * 2.2));
        // comes to a point where the funnel ends in the air
        let tip = smoothstep(cut, cut + 0.10 + 0.25 * cut, k + 0.002);
        let r = r0 * (0.80 + 0.30 * (l - 0.35)) * mix(tip, 1.0, step(cut, 0.02)) * (1.0 + u.look.x * 0.10 * sin(k * 13.0 - time * 0.7));
        let c = axis(k, time); return vec4(c.x + cos(a) * r, k * TOP, c.y + sin(a) * r, l);
    }
    let turn = a - time * clamp(62.0 / (u.look.y * 0.35 + 16.0), 0.35, 2.6) - k * 1.6;
    let l = fbm(vec3(cos(turn) * 2.6, k * 2.4 - time * 0.35, sin(turn) * 2.6));
    let r = (max(u.shape.x * 0.9, 8.0) + u.look.y * 0.40 * sqrt(max(1.0 - k, 0.0))) * (0.35 + 1.2 * l) * u.state.y;
    let c = axis(k * u.look.z / TOP, time);
    return vec4(c.x + cos(a) * r, k * u.look.z * (0.45 + 1.1 * l) * u.state.y - 0.6, c.y + sin(a) * r, l);
}
@vertex
fn vertex(@location(0) v: vec3<f32>) -> Out {
    var out: Out; let a = v.x * 6.2831853;
    let p = place(a, v.y, v.z); let e = 0.035; let k = min(v.y, 0.985);
    let du = place(a + e, k, v.z).xyz - place(a - e, k, v.z).xyz; let dv = place(a, k + 0.012, v.z).xyz - place(a, k, v.z).xyz;
    var n = normalize(cross(dv, du) + vec3(1e-5)); if dot(n.xz, vec2(cos(a), sin(a))) < 0.0 { n = -n; }
    out.p = p.xyz; out.n = n; out.q = vec3(a, v.y, v.z);
    out.dirt = select(1.0 - smoothstep(0.0, u.look.z * 1.9, p.y), 1.0, v.z > 0.5);
    out.clip = position_world_to_clip(p.xyz);
    if v.z > 0.5 && u.state.y < 0.12 { out.clip = vec4(2.0, 2.0, 2.0, 1.0); }
    return out;
}
@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let time = u.state.w; let part = in.q.z;
    if part < 0.5 && in.q.y < 1.0 - u.state.x - 0.01 { discard; }
    let spin = select(clamp(75.0 / (u.shape.x + u.shape.y * 0.3 + 14.0), 0.42, 3.0), clamp(62.0 / (u.look.y * 0.35 + 16.0), 0.35, 2.6), part > 0.5);
    // fine wisps drawn out along the spin
    let turn = in.q.x - time * spin * 1.15 - in.q.y * 7.0; let r = length(in.p.xz - axis(clamp(in.p.y / TOP, 0.0, 1.0), time));
    let s = vec3(cos(turn), 0.0, sin(turn)) * r * 0.055 + vec3(0.0, in.p.y * 0.10 - time * 0.9 - turn * 1.3, 0.0);
    let f = fbm(s); let g = fbm(s * 2.7 + 11.0);
    let nx = fbm(s + vec3(0.35, 0.0, 0.0)) - f; let ny = fbm(s + vec3(0.0, 0.35, 0.0)) - f;
    let n = normalize(in.n + vec3(nx, ny, nx) * 1.5);
    var col = mix(CL * 1.15, CL * 0.95, smoothstep(0.2, 0.9, in.q.y)); let dust = mix(vec3(0.170, 0.138, 0.102), vec3(0.095, 0.082, 0.068), g);
    col = mix(col, dust, in.dirt * select(0.65, 1.0, part > 0.5)) * (0.42 + 1.5 * f * (0.45 + 1.0 * g));
    var l = dot(n, u.sun.xyz) * 0.5 + 0.5; l *= l;
    let far = distance(in.p, view.world_position);
    // darker towards the cloud base and at the foot, where less light gets in
    let shade = mix(0.80, 1.0, smoothstep(0.0, 60.0, in.p.y)) * mix(1.0, 0.62, smoothstep(230.0, 330.0, in.p.y));
    let c = mix(col * shade * (0.62 * (0.9 + 0.2 * n.y) + vec3(0.52, 0.48, 0.43) * l), vec3(0.42, 0.47, 0.46), 1.0 - exp(-far * 0.00004));
    return vec4(c * u.light.rgb * u.light.w * view.exposure + c * u.flash.w * vec3(1.6, 1.9, 2.6), 1.0);
}
