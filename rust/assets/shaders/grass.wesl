import bevy_pbr::render::{
    mesh_functions,
    pbr_functions as fns,
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::{view, globals},
    view_transformations::position_world_to_clip,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
};
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wind: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var plans: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var plans_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var kinds: texture_2d<u32>;

const GAP: f32 = 800.0;
fn hash(p: vec2<f32>) -> f32 { let q = fract(p * vec2(0.1031, 0.1030)); let d = dot(q, q.yx + 33.33); return fract((q.x + q.y + 2.0 * d) * (q.x + d)); }
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn fbm(p: vec2<f32>) -> f32 { return noise(p) * 0.5 + noise(p * 2.1 + 7.0) * 0.3 + noise(p * 4.3 + 3.0) * 0.2; }
fn road_dist(p: vec2<f32>) -> f32 { let q = abs(p - round(p / GAP) * GAP); return min(q.x, q.y); }

const CELLS: i32 = 128;
/// Street plan here: no grass, lawn, gravel, levelled. Same as sim::plan.
fn plan(p: vec2<f32>) -> vec4<f32> {
    let c = round(p / GAP); let at = vec2<i32>(c) + CELLS / 2;
    var k = 0;
    if at.x >= 0 && at.y >= 0 && at.x < CELLS && at.y < CELLS { k = i32(textureLoad(kinds, at, 0).r); }
    return textureSampleLevel(plans, plans_s, p / GAP - c + 0.5, k, 0.0);
}
// same hills as sim::terrain::height
fn height(p: vec2<f32>) -> f32 {
    let h = 3.2 * sin(p.x * 0.0113 + 1.0) * cos(p.y * 0.0097) + 1.8 * sin(p.x * 0.021 - p.y * 0.017) + 0.35 * sin(p.y * 0.06 + p.x * 0.043);
    return h * smoothstep(7.0, 110.0, road_dist(p)) * (1.0 - plan(p).a);
}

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


@vertex
fn vertex(v0: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(v0, v0.instance_index);
    let world = mesh_functions::get_world_from_local(v0.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(world, vec4(v.position, 1.0)).xyz;
    let t = v.uv.y; let up = v.position.y;
    let mid = fbm(p.xz * 0.09); let fine = fbm(p.xz * 0.9);
    // shorter near the gravel, gone on the road and on bare earth, fading out at the edge of the drawn area
    let d = road_dist(p.xz) + (fine - 0.5) * 1.1;
    let here = plan(p.xz); let lawn = smoothstep(0.4, 0.6, here.g);
    let keep = mix(smoothstep(5.5, 7.2, d), 1.0, lawn) * (1.0 - smoothstep(0.35, 0.55, here.r)) * (1.0 - 0.85 * (1.0 - lawn) * smoothstep(0.62, 0.74, mid * 0.6 + fine * 0.45)) * (1.0 - smoothstep(wind.z * 0.72, wind.z, distance(p.xz, view.world_position.xz)));
    let tall = (0.65 + 0.8 * mid) * mix(0.55, 1.0, smoothstep(7.0, 14.0, d)) * mix(1.0, 0.36, lawn);
    // gusts roll across the field
    let sp = length(wind.xy); let dir = wind.xy / max(sp, 0.01); let along = dot(p.xz, dir);
    let gust = 0.55 + 0.45 * sin(along * 0.22 - globals.time * (1.2 + sp * 0.10)) + 0.35 * noise(p.xz * 0.35 - dir * globals.time * sp * 0.3);
    let flutter = 0.10 * sin(globals.time * 7.0 + v.uv.x * 40.0 + p.x * 3.0);
    let bend = min(sp * 0.045, 1.25) * (gust + flutter) * t * t * up * 1.4;
    p.y = height(p.xz) + (up * tall - bend * bend / max(up, 0.05) * 0.35) * keep - (1.0 - keep) * 0.05;
    p.x += dir.x * bend * keep; p.z += dir.y * bend * keep;
    out.world_position = vec4(p, 1.0);
    out.position = position_world_to_clip(p);
    out.world_normal = normalize(mesh_functions::mesh_normal_local_to_world(v.normal, v0.instance_index) + vec3(dir.x, 0.0, dir.y) * bend);
    out.uv = vec2(v.uv.x + 2.0 * step(0.5, lawn), v.uv.y);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = v0.instance_index;
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let big = fbm(in.world_position.xz * 0.011); let t = in.uv.y; let mown = step(1.5, in.uv.x); let k = in.uv.x - 2.0 * mown;
    var c = mix(vec3(0.066, 0.112, 0.026), vec3(0.150, 0.172, 0.048), smoothstep(0.3, 0.72, big));
    c = mix(c, vec3(0.34, 0.28, 0.13), 0.8 * smoothstep(0.90, 0.99, k) * (1.0 - 0.8 * mown));          // some dry blades
    let crop = field(in.world_position.xz); c = mix(c, crop.rgb * (0.7 + 0.6 * k), crop.a * (1.0 - mown));
    c = mix(c, vec3(0.070, 0.135, 0.028), 0.55 * mown);
    c *= (0.7 + 0.6 * fract(k * 7.3)) * mix(0.30, 1.20, t);                 // dark at the roots
    pbr.material.base_color = vec4(c, 1.0);
    pbr.material.diffuse_transmission = 0.35;                               // light glows through thin blades
    pbr.N = normalize(mix(normalize(in.world_normal), vec3(0.0, 1.0, 0.0), 0.45));
    pbr.diffuse_occlusion = vec3(mix(0.35, 1.0, t));
    var out: FragmentOutput;
    out.color = fns::apply_pbr_lighting(pbr);
    out.color = fns::main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
