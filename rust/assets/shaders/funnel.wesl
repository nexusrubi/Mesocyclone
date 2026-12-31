import bevy_pbr::render::{mesh_view_bindings::view, view_transformations::{position_view_to_clip, position_world_to_view}};
struct Look { gnd_top: vec4<f32>, shape: vec4<f32>, look: vec4<f32>, form: vec4<f32>, sun: vec4<f32>, state: vec4<f32>, light: vec4<f32>, flash: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> u: Look;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var map_s: sampler;
struct Vertex { @location(0) corner: vec3<f32>, @location(1) seed: vec4<f32> }
struct Out { @builtin(position) clip: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) q: vec2<f32>, @location(2) n: vec3<f32>, @location(3) x: vec3<f32>, @location(4) y: vec3<f32>, @location(5) col: vec3<f32>, @location(6) a: f32, @location(7) dist: f32, @location(8) kind: f32 }
const CL: vec3<f32> = vec3(0.070, 0.080, 0.084);
const TOP: f32 = 415.0;
fn axis(k: f32, t: f32) -> vec2<f32> { let b = u.shape.w * k * (1.0 - k) * 4.0; return mix(u.gnd_top.xy, u.gnd_top.zw, k * k * (3.0 - 2.0 * k)) + b * vec2(sin(k * 5.2 + t * 0.22 + 0.9), cos(k * 3.9 - t * 0.17)); }
fn rad(k: f32) -> f32 { return mix(u.shape.x, u.shape.y, pow(k, u.shape.z)) + (u.shape.y * 0.10 + 16.0) * pow(smoothstep(0.74, 1.0, k), 2.0); }

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let s1 = v.seed.x; let s2 = v.seed.y; let s3 = v.seed.z; let s4 = v.seed.w; let kind = v.corner.z;
    let gnd = u.gnd_top.xy; let top = u.gnd_top.zw; let shape = u.shape; let look = u.look; let touch_ = u.state.x; let power = u.state.y; let spin = u.state.z; let time = u.state.w;
    var p: vec3<f32>; var vel: vec3<f32>; var size: f32; var a: f32; var col: vec3<f32>; var o2: vec2<f32>; var bump = 0.55;
    if kind < 0.5 { // condensation funnel: climbs the vortex wall
        let life = mix(9.0, 15.0, s4); let k = fract(s1 + time / life); var r = rad(k) * (1.03 - 0.12 * s2 * s2);
        let an = s3 * 6.2832 - k * life * clamp(75.0 / (shape.x + shape.y * 0.3 + 14.0), 0.42, 3.0) - k * 1.4; let c = axis(k, time);
        // slow waves and torn edges, so the wall never looks like a solid tube
        r *= 1.0 + look.x * 0.16 * sin(an * 2.0 + k * 3.0 + time * 0.5) + look.x * 0.22 * sin(k * 13.0 - time * 0.7 + s3 * 2.0) * k; r += s4 * s4 * s4 * look.x * (r * 0.45 + 9.0);
        o2 = vec2(cos(an), sin(an)); p = vec3(c.x + o2.x * r, k * TOP, c.y + o2.y * r); vel = vec3(o2.y, 0.35, -o2.x);
        size = clamp(r * mix(0.08, 0.22, s4) + 2.6, 3.0, 30.0); let cut = 1.0 - touch_;
        a = 0.42 * (1.0 - 0.5 * s4 * s4) * smoothstep(cut - 0.02, cut + 0.10, k) * (1.0 - smoothstep(0.84, 1.0, k));
        col = mix(CL * 1.2, CL, smoothstep(0.2, 0.9, k)) * (1.0 + 0.22 * (s1 - 0.5)); col = mix(col, vec3(0.135, 0.112, 0.086), (1.0 - smoothstep(0.0, look.z * 2.0, p.y)) * 0.6);
    } else if kind < 1.5 { // debris cloud: flung out, lifted, falling back
        let life = mix(3.5, 8.0, s4); let ph = fract(s1 + time / life); let r = max(shape.x * 0.8, 8.0) + look.y * mix(0.35, 1.05, s2) * (0.25 + 0.75 * sin(ph * 2.2));
        let y = look.z * mix(0.10, 2.4, s4 * s4) * sin(ph * 3.0) * (1.1 - 0.6 * r / (look.y * 1.3)); let an = s3 * 6.2832 - ph * life * clamp(62.0 / (r * 0.55 + 16.0), 0.35, 2.6);
        o2 = vec2(cos(an), sin(an)); p = vec3(gnd.x + o2.x * r, max(y, 1.0) + 2.0, gnd.y + o2.y * r); vel = vec3(o2.y, 0.2, -o2.x);
        size = mix(0.07, 0.20, s3) * look.y * (0.6 + 0.7 * ph) + 3.0; a = 0.36 * (0.25 + 0.75 * smoothstep(-0.4, 0.8, sin(an * 3.0 + s4 * 4.0 + r * 0.05))) * smoothstep(0.0, 0.15, ph) * (1.0 - smoothstep(0.55, 1.0, ph)) * power;
        col = mix(vec3(0.175, 0.142, 0.106), vec3(0.105, 0.090, 0.073), s4); bump = 0.8;
    } else if kind < 2.5 { // wall cloud: ragged lowered ring turning under the base
        let r = (175.0 + shape.y * 0.8) * mix(0.25, 1.25, sqrt(s2)); let an = s3 * 6.2832 - spin * 9.0 * (1.4 - 0.5 * s2); o2 = vec2(cos(an), sin(an)); let lob = 0.5 + 0.5 * sin(an * 2.0 + time * 0.16 + 1.0);
        p = vec3(top.x + o2.x * r, 248.0 + s2 * 48.0 + 40.0 * (s4 - 0.5) - 18.0 * lob + 10.0 * sin(time * 0.5 + s1 * 30.0), top.y + o2.y * r * 0.86); vel = vec3(o2.y, 0.0, -o2.x);
        size = mix(11.0, 30.0, s1); a = 0.15 * smoothstep(0.75, 1.0, u.form.w) * (1.0 - smoothstep(0.8, 1.25, s2 * 1.25)); col = CL * mix(0.80, 0.98, 1.0 - s4); bump = 0.6;
    } else if kind < 3.5 { // scud torn off the ground and pulled up into the wall cloud
        let ph = fract(s1 + time / mix(14.0, 24.0, s4)); let r = mix(520.0, 120.0, ph) + shape.y * 0.5; let an = s3 * 6.2832 - time * 0.10 - ph * 2.6; o2 = vec2(cos(an), sin(an));
        p = vec3(top.x + o2.x * r, mix(150.0, 300.0, ph * ph) + s2 * 40.0, top.y + o2.y * r); vel = vec3(o2.y, 0.25, -o2.x); size = mix(10.0, 30.0, s2); a = 0.14 * sin(ph * 3.14159) * smoothstep(0.5, 0.95, u.form.w); col = CL * 1.1;
    } else if kind < 4.5 { // inflow dust racing along the ground
        let ph = fract(s1 + time / mix(5.0, 10.0, s4)); let r = mix(look.y * 3.2 + 160.0, look.y * 0.55, ph); let an = s3 * 6.2832 - ph * 2.3 - time * 0.05; o2 = vec2(cos(an), sin(an));
        p = vec3(gnd.x + o2.x * r, 3.0 + s2 * 12.0, gnd.y + o2.y * r); vel = vec3(o2.y * 0.8 - o2.x * 0.6, 0.0, -o2.x * 0.8 - o2.y * 0.6); size = mix(10.0, 30.0, s2); a = 0.07 * sin(ph * 3.14159) * power; col = vec3(0.160, 0.135, 0.100);
    } else { // solid debris: boards, branches, sheet metal
        let life = mix(4.0, 11.0, s4); let ph = fract(s1 + time / life); let r = shape.x + look.y * mix(0.15, 0.95, s2); let an = s3 * 6.2832 - ph * life * clamp(75.0 / (r * 0.6 + 14.0), 0.5, 3.0); o2 = vec2(cos(an), sin(an));
        p = vec3(gnd.x + o2.x * r, (look.z * 2.6 * s4 + 20.0) * sin(ph * 3.0) + 3.0, gnd.y + o2.y * r); vel = vec3(o2.y, 0.4 * cos(ph * 3.0), -o2.x); size = mix(0.5, 1.5, s2 * s2) * (0.4 + 0.6 * abs(sin(time * 7.0 * s3 + s1 * 20.0))); a = power; col = vec3(0.030, 0.026, 0.022);
    }
    var e = position_world_to_view(p); let centre = select(gnd, top, kind > 1.5 && kind < 3.5);
    let mid = position_world_to_view(vec3(centre.x, p.y, centre.y)).z; let slice = floor(clamp((mid - e.z) / max(length(p.xz - centre), 40.0) * 0.5 + 0.5, 0.0, 0.999) * 4.0);
    let r3 = mat3x3(view.view_from_world[0].xyz, view.view_from_world[1].xyz, view.view_from_world[2].xyz);
    let vv = r3 * vel; let dir = normalize(vv.xy + vec2(1e-4, 0.0)); let stretch = select(1.0 + 0.35 * length(vv.xy) * select(0.45, 1.0, kind < 0.5 || kind > 3.5), 1.6, kind > 4.5); let q = v.corner.xy;
    e = vec3(e.xy + (dir * q.x * stretch + vec2(-dir.y, dir.x) * q.y) * size, e.z);
    out.clip = position_view_to_clip(e); if slice != u.sun.w || a <= 0.0 { out.clip = vec4(2.0, 2.0, 2.0, 1.0); }
    out.dist = -e.z; out.kind = kind; let ce = floor(s1 * 3.999); out.uv = (vec2(ce % 2.0, floor(ce * 0.5)) + q * 0.488 + 0.5) * 0.5; out.q = q; out.a = a * smoothstep(1.0, 12.0, -e.z);
    let back = transpose(r3); out.n = normalize(vec3(o2.x, 0.12, o2.y)); out.x = back * vec3(dir, 0.0) * bump; out.y = back * vec3(-dir.y, dir.x, 0.0) * bump; out.col = col;
    return out;
}
@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let t = textureSample(map, map_s, in.uv); var a = t.a * in.a; var n = normalize(in.n + in.x * (t.r - 0.5) * 0.5 + in.y * (t.g - 0.5) * 0.5);
    if in.kind > 4.5 { a = in.a * step(abs(in.q.y), 0.35); n = in.n; }
    if a < 0.004 { discard; }
    var l = dot(n, u.sun.xyz) * 0.5 + 0.5; l *= l;
    let c = mix(in.col * (0.62 * (0.9 + 0.2 * n.y) + vec3(0.52, 0.48, 0.43) * l), vec3(0.42, 0.47, 0.46), 1.0 - exp(-in.dist * 0.00004));
    return vec4(c * u.light.rgb * u.light.w * view.exposure + c * u.flash.w * vec3(1.6, 1.9, 2.6), 1.0) * a;
}
