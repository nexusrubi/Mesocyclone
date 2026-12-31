// Wind across the whole screen, drawn over the picture like part of the HUD.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
@group(1) @binding(0) var<uniform> u: vec4<f32>; // time, strength, brightness, how deep inside
fn hash(p: vec2<f32>) -> f32 { let q = fract(p * vec2(0.1031, 0.1030)); let r = q + dot(q, q.yx + 33.33); return fract((r.x + r.y) * r.x * 7.13); }
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let k = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), k.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), k.x), k.y);
}
@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = u.x; let power = u.y; if power < 0.01 { discard; }
    let wide = in.size.x / max(in.size.y, 1.0); let p = (in.uv - 0.5) * vec2(wide, 1.0);
    var a = 0.0; var light = 0.0;
    for (var j = 0; j < 5; j++) {
        let f = f32(j); let tilt = 0.10 + 0.05 * sin(f * 2.4 + t * 0.7); let c = cos(tilt); let s = sin(tilt);
        // the streaks bow and wobble a little as the gusts pass
        var q = vec2(c * p.x + s * p.y, c * p.y - s * p.x); q.y += 0.035 * sin(q.x * 2.2 - t * (3.0 + f) + f * 1.9);
        let run = q.x * (0.75 + f * 0.22) - t * (3.4 + f * 0.9);
        let thin = noise(vec2(run * 1.3 + f * 17.0, q.y * (34.0 + f * 30.0) + f * 41.0));
        let gust = noise(vec2(run * 0.8 + f * 5.0, q.y * 3.2 + f * 9.0));
        let line = smoothstep(0.98 - 0.24 * power, 1.16 - 0.20 * power, thin * 0.62 + gust * 0.62);
        a += line * (0.34 - f * 0.04); light += line * (0.55 + 0.45 * thin);
    }
    // fully inside there is nothing but wind: solid sheets of cloud tearing past in depth
    let bow = p.y + 0.05 * sin(p.x * 1.7 - t * 2.6);
    let far = noise(vec2(p.x * 0.7 - t * 1.6, bow * 2.6 + p.x * 0.35)); let mid = noise(vec2(p.x * 1.2 - t * 3.1, bow * 6.5 + p.x * 0.7 + 7.0));
    let near = noise(vec2(p.x * 1.6 - t * 5.2, bow * 19.0 + p.x * 1.3 + 3.0)); let hair = noise(vec2(p.x * 2.2 - t * 7.5, bow * 85.0 + p.x * 3.0));
    let pulse = 0.88 + 0.12 * sin(t * 5.3) * sin(t * 3.1); let sheet = (far * 0.34 + mid * 0.30 + near * 0.22 + hair * 0.14) * pulse;
    a = clamp(a * power * (0.72 + 0.55 * smoothstep(0.15, 0.95, length(p))), 0.0, 0.74);
    let streak = mix(vec3(0.075, 0.084, 0.086), vec3(0.33, 0.345, 0.335), clamp(light * 0.55, 0.0, 1.0));
    var wall = mix(vec3(0.030, 0.035, 0.037), vec3(0.265, 0.280, 0.274), smoothstep(0.26, 0.74, sheet));
    wall = mix(wall, vec3(0.40, 0.415, 0.40), clamp(light * 0.22, 0.0, 0.5)) * (1.0 - 0.35 * smoothstep(0.3, 1.0, length(p)));
    let solid = smoothstep(0.0, 0.85, u.w + (sheet - 0.5) * 0.7 * u.w * (1.0 - u.w));
    return vec4(mix(streak, wall, solid) * u.z, mix(a, 1.0, solid));
}
