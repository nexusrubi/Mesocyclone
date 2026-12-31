import bevy_pbr::render::{
    pbr_functions as fns,
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::view,
    mesh_functions::get_tag,
    forward_io::{VertexOutput, FragmentOutput},
};
// one material for every building. A corner's alpha is its sheet: 0-5 surfaces, 6 glass, 7 only color, 8 and up the models' own pictures
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var photo: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var photo_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var bumps: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> look: vec4<f32>; // x: night

fn hash(p: vec3<f32>) -> f32 { var q = fract(p * 0.1031); q += dot(q, q.zyx + 31.32); return fract((q.x + q.y) * q.z); }
// house paints; 0 to 3 keep the model's own
fn paint(k: u32) -> vec3<f32> {
    switch k { case 4u: { return vec3(1.0, 0.90, 0.68); } case 5u: { return vec3(0.72, 0.84, 0.98); } case 6u: { return vec3(0.76, 0.92, 0.72); } case 7u: { return vec3(0.98, 0.78, 0.66); }
        case 8u: { return vec3(0.62, 0.64, 0.66); } case 9u: { return vec3(1.0, 0.97, 0.90); } case 10u: { return vec3(0.80, 0.70, 0.58); } case 11u: { return vec3(0.56, 0.68, 0.80); } default: { return vec3(1.0); } }
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var plain = in; plain.color = vec4(1.0);
    var pbr = pbr_input_from_standard_material(plain, is_front);
    let code = i32(in.color.a); let k = code & 255; let tag = get_tag(in.instance_index);
    let sheet = select(k, k - 2, k > 7);
    let dx = dpdx(in.uv); let dy = dpdy(in.uv);
    let far = distance(in.world_position.xyz, view.world_position.xyz);
    let c = textureSampleGrad(photo, photo_s, in.uv, select(sheet, 4, k == 6 || k == 7), dx, dy);
    var b = textureSampleGrad(bumps, photo_s, in.uv, min(sheet, 5), dx, dy).xy * 2.0 - 1.0;
    var n = normalize(in.world_normal);
    if dot(n, view.world_position.xyz - in.world_position.xyz) < 0.0 { n = -n; }
    // direction of the texture on the surface, from how it changes across the screen
    let px = dpdx(in.world_position.xyz); let py = dpdy(in.world_position.xyz);
    let t = (px * dy.y - py * dx.y) * sign(dx.x * dy.y - dy.x * dx.y);
    let tangent = normalize(t - n * dot(n, t) + vec3(1e-6, 0.0, 0.0));
    let bitan = cross(n, tangent);
    b *= 1.0 - 0.8 * smoothstep(40.0, 160.0, far);
    var col = c.rgb * in.color.rgb; var rough = 0.82; var metal = 0.0; var glass = 0.0;
    if k < 6 { rough = clamp(c.a, 0.3, 1.0); if k == 5 { metal = 0.35; } }
    else {
        b = vec2(0.0);
        if k == 6 { col = in.color.rgb; glass = 1.0; } else if k == 7 { col = in.color.rgb; }
        else {
            // railings and lattices have holes; dark window panes are marked the same way but on walls of buildings that have them
            if code > 255 { if c.a < 0.45 { discard; } } else { glass = (1.0 - c.a) * step(abs(n.y), 0.5); }
        }
    }
    // each house has its own paint and roof
    let p = tag & 255u; let own = f32((tag >> 8u) & 255u) / 255.0;
    if p > 0u && k > 6 && glass < 0.5 {
        if abs(n.y) < 0.35 { let l = dot(col, vec3(0.3, 0.6, 0.1)); col = mix(col, vec3(l), 0.25) * paint(p) * smoothstep(0.02, 0.12, l) + col * (1.0 - smoothstep(0.02, 0.12, l)); }
        else if n.y > 0.35 { col *= mix(vec3(0.80, 0.80, 0.84), vec3(1.45, 1.22, 1.02), own); }
    }
    if k == 2 || k == 4 { col *= 0.86 + 0.14 * smoothstep(0.0, 1.6, in.world_position.y); }
    rough = mix(rough, 0.07, glass); col = mix(col, col * 0.5 + 0.01, glass);
    if glass > 0.5 { pbr.material.reflectance = vec3(0.9); }
    pbr.material.base_color = vec4(col, 1.0);
    pbr.material.perceptual_roughness = rough; pbr.material.metallic = metal;
    pbr.N = normalize(n + (tangent * b.x - bitan * b.y) * 0.8);
    var out: FragmentOutput;
    out.color = fns::apply_pbr_lighting(pbr);
    // people at home: some rooms are lit after dark, until the power goes
    if look.x > 0.01 && glass > 0.05 && (tag >> 16u) == 0u {
        let room = floor(in.world_position.xyz / vec3(3.1, 2.9, 3.1)); let h = hash(room + own * 57.0);
        if h < 0.48 { let warm = mix(vec3(1.0, 0.56, 0.22), vec3(1.0, 0.80, 0.55), fract(h * 37.0)); out.color += vec4(warm * warm * glass * look.x * (0.10 + 0.55 * fract(h * 91.0)) * (0.55 + 0.6 * fract(in.world_position.y / 2.9)) * (0.75 + 0.5 * hash(floor(in.world_position.xyz * 1.4))), 0.0); }
    }
    out.color = fns::main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
