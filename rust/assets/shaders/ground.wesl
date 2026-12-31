import bevy_pbr::render::{
    pbr_types,
    pbr_types::pbr_input_new,
    pbr_functions as fns,
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::view,
    forward_io::{VertexOutput, FragmentOutput},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var photo: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var photo_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var bumps: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var plans: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var kinds: texture_2d<u32>;

const GAP: f32 = 800.0;
const CELLS: i32 = 128;
/// Street plan here: no grass, lawn, gravel, levelled. Same as sim::plan.
fn plan(p: vec2<f32>) -> vec4<f32> {
    let c = round(p / GAP); let at = vec2<i32>(c) + CELLS / 2;
    var k = 0;
    if at.x >= 0 && at.y >= 0 && at.x < CELLS && at.y < CELLS { k = i32(textureLoad(kinds, at, 0).r); }
    return textureSampleLevel(plans, photo_s, p / GAP - c + 0.5, k, 0.0);
}
fn hash(p: vec2<f32>) -> f32 { let q = fract(p * vec2(0.1031, 0.1030)); let d = dot(q, q.yx + 33.33); return fract((q.x + q.y + 2.0 * d) * (q.x + d)); }
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn fbm(p: vec2<f32>) -> f32 { return noise(p) * 0.5 + noise(p * 2.1 + 7.0) * 0.3 + noise(p * 4.3 + 3.0) * 0.2; }

/// Crops: farmland is split into fields. rgb color, a: how much of the prairie it replaces.
fn field(p: vec2<f32>) -> vec4<f32> {
    let half = p / 400.0; let c = floor(half); let h = hash(c + 11.0);
    // some quarters are cut into strips
    let strips = select(1.0, 2.0, hash(c + 5.0) > 0.55);
    let t = fract(half); let way = hash(c + 8.0) > 0.5;
    let k = floor(select(t.x, t.y, way) * strips); let f = fract(h * 7.31 + k * 0.377);
    let e = min(min(t.x, 1.0 - t.x), min(t.y, 1.0 - t.y)) * 400.0;
    var col = vec4(0.0);
    if f < 0.30 { col = vec4(0.235, 0.185, 0.072, 0.88); }       // ripe wheat
    else if f < 0.50 { col = vec4(0.070, 0.125, 0.026, 0.85); }  // young corn
    else if f < 0.66 { col = vec4(0.112, 0.074, 0.046, 0.92); }  // tilled soil
    let row = select(p.x, p.y, way);
    let far = fwidth(row);
    col = vec4(col.rgb * (1.0 + 0.10 * sin(row * 0.9) * (1.0 - smoothstep(1.0, 4.0, far)) + 0.07 * sin(row * 0.115)), col.a * smoothstep(11.0, 13.0, e));
    return col;
}

struct Surf { c: vec3<f32>, r: f32, n: vec2<f32> }
// two scales and angles of the same photo, so it never looks tiled
fn surf(layer: i32, uv: vec2<f32>, blend: f32, dx: vec2<f32>, dy: vec2<f32>) -> Surf {
    let m = mat2x2<f32>(0.8, 0.6, -0.6, 0.8) * 0.29;
    let a = textureSampleGrad(photo, photo_s, uv, layer, dx, dy);
    let b = textureSampleGrad(photo, photo_s, m * uv, layer, m * dx, m * dy);
    let na = textureSampleGrad(bumps, photo_s, uv, layer, dx, dy).xy * 2.0 - 1.0;
    let nb = textureSampleGrad(bumps, photo_s, m * uv, layer, m * dx, m * dy).xy * 2.0 - 1.0;
    let c = mix(a, b, blend);
    return Surf(c.rgb, c.a, mix(na, nb, blend));
}
fn over(a: Surf, b: Surf, k: f32) -> Surf { return Surf(mix(a.c, b.c, k), mix(a.r, b.r, k), mix(a.n, b.n, k)); }

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xz;
    let far = distance(in.world_position.xyz, view.world_position.xyz);
    let q = p - round(p / GAP) * GAP;             // offset from the nearest north-south and east-west road
    let ns = abs(q.x) < abs(q.y);                 // the nearest road runs north-south
    let d = select(abs(q.y), abs(q.x), ns);       // distance from its centre line
    let along = select(p.x, p.y, ns);
    let side = select(q.y, q.x, ns);
    let dx = dpdx(p); let dy = dpdy(p);
    let blend = 0.25 + 0.35 * smoothstep(20.0, 120.0, far);
    let big = fbm(p * 0.011); let mid = fbm(p * 0.09); let fine = fbm(p * 0.9);
    let wet = look.x;

    // grass, with bare earth where it is worn
    var g = surf(0, p * 0.40, blend, dx * 0.40, dy * 0.40);
    // keep the photo's light and dark, but tint it the greens of a wet spring prairie
    let lum = dot(g.c, vec3(0.3, 0.6, 0.1)) / 0.11;
    g.c = mix(vec3(0.058, 0.092, 0.024), vec3(0.128, 0.142, 0.042), smoothstep(0.3, 0.72, big)) * mix(1.0, lum, 0.8) * (0.72 + 0.56 * mid);
    let here = plan(p); let lawn = smoothstep(0.4, 0.6, here.g);
    g.c = mix(g.c, vec3(0.066, 0.098, 0.030) * mix(1.0, lum, 0.7) * (0.85 + 0.3 * mid), 0.75 * lawn);
    let crop = field(p); g.c = mix(g.c, crop.rgb * mix(1.0, lum, 0.5) * (0.8 + 0.4 * mid), crop.a * (1.0 - lawn));
    let mud = surf(2, p * 0.33, blend, dx * 0.33, dy * 0.33);
    g = over(g, mud, smoothstep(0.62, 0.74, mid * 0.6 + fine * 0.45) * 0.8 * (1.0 - lawn) * (1.0 - 0.7 * crop.a));
    // gravel shoulder with a ragged edge
    let edge = d + (fine - 0.5) * 1.1 + (mid - 0.5) * 0.8;
    var gr = surf(3, p * 0.55, 0.2, dx * 0.55, dy * 0.55); gr.c *= vec3(0.86, 0.78, 0.66);
    var s = over(gr, g, max(smoothstep(5.6, 6.6, edge), lawn * smoothstep(4.2, 4.5, d)));
    s = over(s, gr, smoothstep(0.35, 0.65, here.b + (fine - 0.5) * 0.5));
    // asphalt
    let ruv = select(p, p.yx, ns);
    let rdx = select(dx, dx.yx, ns); let rdy = select(dy, dy.yx, ns);
    var a = surf(1, ruv * 0.30, 0.10 + 0.3 * smoothstep(6.0, 60.0, far), rdx * 0.30, rdy * 0.30);
    let tk = (abs(abs(side) - 1.85) - 0.80) / 0.34; let track = exp(-tk * tk);
    a.c = mix(vec3(dot(a.c, vec3(0.333))), a.c, 0.5) * (0.62 + 0.30 * mid) * (1.0 - 0.16 * track);
    // sealed cracks and patches
    let crack = abs(noise(vec2(along * 0.16, side * 0.55 + 9.0)) - 0.5) + abs(noise(p * 1.7) - 0.5) * 0.05;
    a.c *= 1.0 - 0.60 * smoothstep(0.012, 0.004, crack) * smoothstep(0.45, 0.6, big + 0.12);
    let patch_ = step(0.90, hash(floor(vec2(along / 7.0, side / 2.1)) + 3.0)); a.c *= 1.0 - 0.24 * patch_;
    // paint: double yellow, white edge lines, worn by tires; none inside crossings
    let cross_ = max(abs(q.x), abs(q.y)) < 10.0;
    let w = fwidth(side) + 0.004;
    let wear = 0.55 + 0.45 * smoothstep(0.25, 0.65, fine + 0.2 * mid);
    let yellow = 1.0 - smoothstep(0.055, 0.055 + w, abs(abs(side) - 0.13));
    let white = 1.0 - smoothstep(0.06, 0.06 + w, abs(abs(side) - 3.62));
    if !cross_ { a.c = mix(a.c, vec3(0.62, 0.40, 0.05), yellow * wear); a.c = mix(a.c, vec3(0.66, 0.66, 0.62), white * wear); a.r = mix(a.r, 0.55, max(yellow, white) * wear); }
    s = over(a, s, smoothstep(4.12, 4.24, d + (fine - 0.5) * 0.30));

    // pavement laid on top of the ground: side streets, parking lots, concrete, curbs, paint
    if look.y > 0.5 {
        let k = i32(look.y + 0.5);
        s = surf(1, p * 0.30, 0.2 + 0.3 * smoothstep(6.0, 60.0, far), dx * 0.30, dy * 0.30);
        let grey = vec3(dot(s.c, vec3(0.333)));
        s.c = mix(grey, s.c, 0.4) * (0.62 + 0.36 * mid);
        s.c *= 1.0 - 0.5 * smoothstep(0.014, 0.005, abs(noise(p * 0.21 + 4.0) - 0.5) + abs(noise(p * 1.9) - 0.5) * 0.04) * smoothstep(0.4, 0.6, big + 0.1);
        if k == 2 { s.c *= 1.25; s.c = mix(s.c, vec3(0.03), 0.5 * smoothstep(0.62, 0.8, noise(p * 0.7) * 0.7 + fine * 0.3)); }
        if k == 3 || k == 4 {
            s = surf(4, p * 0.35, 0.3, dx * 0.35, dy * 0.35);
            s.c = mix(vec3(dot(s.c, vec3(0.333))), s.c, 0.6) * vec3(1.10, 1.06, 0.98) * (0.72 + 0.4 * mid);
            if k == 3 {
                // poured in squares, with cut joints
                let j = abs(fract(p / 1.7) - 0.5) * 1.7; let w = fwidth(p) * 0.7 + 0.008;
                let cut = max(smoothstep(0.85 - w.x - 0.006, 0.85, j.x), smoothstep(0.85 - w.y - 0.006, 0.85, j.y));
                s.c *= (1.0 - 0.45 * cut * (1.0 - smoothstep(30.0, 90.0, far))) * (0.90 + 0.2 * hash(floor(p / 1.7 + 0.5)));
            }
        }
        if k == 7 { s.c = vec3(0.20, 0.14, 0.11); s.r = 0.45; s.n = vec2(0.0); }
        if k == 8 { s = gr; s.c *= 0.75; }
        if k == 5 || k == 6 {
            let wear2 = 0.5 + 0.5 * smoothstep(0.25, 0.6, fine + 0.25 * mid);
            s.c = mix(s.c, select(vec3(0.66, 0.66, 0.62), vec3(0.62, 0.40, 0.05), k == 6), wear2); s.r = 0.55;
        }
    }

    let soil = select(smoothstep(4.12, 4.24, d), 0.0, look.y > 0.5);
    s.r = mix(s.r, 1.0, 0.8 * soil); pbr.material.reflectance *= 1.0 - 0.75 * soil;
    // rain: darker, shinier, puddles in the low wheel tracks
    let road = select(1.0 - smoothstep(4.0, 4.3, d), 0.8 * f32(look.y < 2.5), look.y > 0.5);
    let puddle = wet * smoothstep(0.44, 0.60, mid * 0.75 + fine * 0.22 + 0.16 * track * road) * road;
    s.c *= 1.0 - 0.45 * wet * (0.5 + 0.5 * s.r);
    s.r = mix(mix(s.r, 0.42, wet * 0.6), 0.04, puddle); s.n *= 1.0 - puddle;

    pbr.material.base_color = vec4(s.c, 1.0);
    pbr.material.perceptual_roughness = clamp(s.r, 0.05, 1.0);
    let n = normalize(in.world_normal);
    let bump = s.n * (1.0 - 0.6 * smoothstep(20.0, 150.0, far));
    pbr.N = normalize(n + vec3(bump.x, 0.0, -bump.y) * 0.9);

    var out: FragmentOutput;
    out.color = fns::apply_pbr_lighting(pbr);
    out.color = fns::main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
