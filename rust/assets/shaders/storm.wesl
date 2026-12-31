// Raymarches the supercell into a panorama around the camera, one tile at a time.
// Output: rgb = cloud light already multiplied by its cover, a = cover.
struct Storm {
    cam: vec4<f32>,     // w: time
    centre: vec4<f32>,  // w: spin
    sun: vec4<f32>,     // w: seed
    form: vec4<f32>,    // tower, anvil, rain, rotation, each 0 to 1
    kind: vec4<f32>,    // tower width, flare at the base, stripes, rain wrapping
    rain: vec4<f32>,    // offset x and z, radius, density
    tile: vec4<u32>,    // x, y offset in pixels; z: steps
    extra: vec4<f32>,   // x: funnel width at the cloud, y: lightning
}
@group(0) @binding(0) var<uniform> u: Storm;
@group(0) @binding(1) var noise_t: texture_3d<f32>;
@group(0) @binding(2) var noise_s: sampler;
@group(0) @binding(3) var out_t: texture_storage_2d<rgba16float, write>;

const B: f32 = 450.0;
fn n2(p: vec3<f32>) -> vec2<f32> { return textureSampleLevel(noise_t, noise_s, p, 0.0).rg; }
fn rot(a: f32) -> mat2x2<f32> { let c = cos(a); let s = sin(a); return mat2x2(c, -s, s, c); }
fn smin(a: f32, b: f32, k: f32) -> f32 { let h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }

fn cloud(w: vec3<f32>) -> f32 {
    let p = w - vec3(u.centre.x, 0.0, u.centre.z); let y = p.y;
    if y < 150.0 { return 190.0 - y; }
    let form = u.form; let kind = u.kind; let spin = u.centre.w; let seed = u.sun.w;
    let top = mix(900.0, 3620.0, form.x); let gr = mix(0.42, 1.0, form.x); let rt = form.w;
    let q = p.xz - vec2(0.13, -0.06) * max(y - B, 0.0); let r = length(q); let a = atan2(q.y, q.x);
    // smooth, striped lower tower once it rotates; boiling cauliflower above
    let low = (1.0 - smoothstep(1150.0, 1750.0, y)) * max(rt, 1.0 - smoothstep(B, B + 260.0, y));
    var rad = (1240.0 - 180.0 * smoothstep(B, 1050.0, y) + 330.0 * smoothstep(1100.0, 2100.0, y) + 900.0 * smoothstep(2500.0, 3400.0, y) * form.y) * kind.x * gr * mix(0.45, 1.0, 1.0 - smoothstep(top - 900.0, top + 80.0, y)) + kind.y * gr * exp(-max(y - B, 0.0) / 210.0);
    let hx = y * 0.030 + a + spin * 2.5;
    rad += low * rt * kind.z * (sin(hx + 0.7 * sin(hx)) * 58.0 + sin(y * 0.058 - a * 2.0 + spin * 4.0) * 22.0);
    let tq = rot(spin * low) * q;
    let sp = vec3(tq.x, y, tq.y);
    let wp = vec3(sp.x, sp.y, sp.z) + 150.0 * (n2(sp.zxy * 0.00031).xyx - 0.5);
    let n = n2(wp * 0.00023 + seed); let m = n2(wp.zxy * 0.00083 + 0.3); let n4 = n2(wp.yzx * 0.0031 + 0.7); let n5 = n2(wp * 0.0093 + 0.2).y - 0.5;
    var d = max(r - rad, max(B - y, y - top)) * 0.8;
    d -= mix((720.0 * (n.y - 0.26) + 230.0 * (m.y - 0.40)) * mix(0.6, 1.0, form.x) + 95.0 * (n4.y - 0.5) + 34.0 * n5, 70.0 * (m.x - 0.5) + 90.0 * (n.x - 0.5) + 16.0 * (n4.x - 0.5) + 7.0 * n5, low);
    // anvil, blown downwind
    if form.y > 0.02 {
        let e = p - vec3(1900.0 * form.y, 3330.0, -1900.0 * form.y); let un = 1.0 - smoothstep(3000.0, 3400.0, y);
        let ar = vec3(5600.0, 250.0, 3000.0) * mix(0.25, 1.0, form.y);
        let an = n2(vec3(p.x * 0.00016, y * 0.0007, p.z * 0.00030) + 0.6);
        let av = (length(e / ar) - 1.0) * ar.y * 1.1 - (an.x - 0.05) * 230.0 * (1.0 - 0.55 * un) - un * 24.0 * n2(vec3(p.x, y * 0.6, p.z) * 0.0013).y;
        d = smin(d, av, 520.0);
    }
    // rain-free base running out over the rain core and the flanking line
    let f = p - vec3(900.0 * gr, B + 230.0, -500.0 * gr); let fr = length(f.xz / (vec2(1600.0, 1180.0) * gr * mix(1.0, kind.x, 0.6)));
    var bs = max((fr - 1.0) * 900.0, max(-f.y - 230.0, f.y - 330.0 * (1.0 - fr * 0.75)));
    bs -= (n.x - 0.45) * 420.0 * smoothstep(-230.0, 60.0, f.y) + (m.y - 0.3) * 190.0 * smoothstep(-230.0, 0.0, f.y) + (m.x - 0.5) * 60.0 + (n4.x - 0.5) * 26.0;
    d = smin(d, bs, 420.0);
    let g = p - vec3(-1900.0 * gr, B + 130.0, 350.0); let tw = 1.0 - length(g.xz / vec2(1500.0 * gr, 420.0));
    d = smin(d, max(-tw * 380.0, max(B - y, y - (B + 260.0 + 900.0 * max(0.0, tw) * n.y * (1.0 + g.x / 1500.0)))) - m.y * 90.0 - 30.0 * n5, 130.0);
    // shelf cloud on the rain side of a high precip storm: two stacked ragged plates
    if kind.w > 0.3 {
        let sr = length((p.xz - vec2(500.0, -300.0)) / vec2(1.0, 0.85)); let pl = 430.0 - 70.0 * step(y, 392.0);
        let ar2 = smoothstep(-0.1, 0.5, dot(normalize(p.xz + 1.0), vec2(0.55, 0.83)));
        d = smin(d, max(abs(sr - 1750.0 - (y - 330.0) * 1.1) - pl * 0.42, max(330.0 - y, y - 600.0)) + 700.0 * (1.0 - ar2 * form.z) - (n4.x - 0.5) * 70.0 - (m.x - 0.5) * 70.0, 90.0);
    }
    // rotating wall cloud and tail cloud, lowering as the rotation tightens
    if rt > 0.3 {
        let g1 = smoothstep(0.45, 1.0, rt); let lo = mix(470.0, 250.0, g1); let wq = rot(spin * 6.0) * p.xz;
        let wn = n2(vec3(wq * 0.0024, y * 0.004)); let wr = length(p.xz);
        let wb = max(wr * (1.0 + 0.22 * sin(atan2(wq.y, wq.x) * 2.0 + 0.6)) - (290.0 + (y - 240.0) * 0.55 + u.extra.x * 0.8) * mix(0.6, 1.0, g1), max(lo + wr * 0.05 - y, y - 620.0));
        d = smin(d, wb - (wn.x - 0.45) * 95.0 * g1 - (wn.y - 0.4) * 60.0 * g1 - (n4.y - 0.5) * 60.0 - n5 * 26.0, 80.0);
        let tc = p - vec3(620.0, mix(500.0, 345.0, g1), -150.0);
        d = smin(d, (length(tc / vec3(520.0, 46.0, 120.0)) - 1.0) * 46.0 - (wn.x - 0.45) * 60.0 - (m.y - 0.4) * 40.0, 80.0);
    }
    return d;
}
// around the horizon left to right, more detail near the horizon than overhead
fn pano_dir(q: vec2<f32>) -> vec3<f32> { let el = q.y * q.y * 1.6208 - 0.05; let a = (q.x - 0.5) * 6.2831853; return vec3(cos(a) * cos(el), sin(el), sin(a) * cos(el)); }

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let px = id.xy + u.tile.xy; let size = vec2<f32>(textureDimensions(out_t));
    if px.x >= u32(size.x) || px.y >= u32(size.y) { return; }
    let rd = pano_dir((vec2<f32>(px) + 0.5) / size); let ro = u.cam.xyz; let sun = u.sun.xyz; let form = u.form;
    // rain core: soft vertical cylinder, solved exactly
    let ox = ro.xz - (vec2(u.centre.x, u.centre.z) + u.rain.xy); let rr = u.rain.z; let qa = dot(rd.xz, rd.xz) + 1e-6; let qb = dot(ox, rd.xz); let disc = qb * qb - qa * (dot(ox, ox) - rr * rr);
    var t_rain = 1e9; var a_rain = 0.0;
    if disc > 0.0 && form.z > 0.01 {
        let s = sqrt(disc); let t0 = max((-qb - s) / qa, 0.0); var t1 = (-qb + s) / qa; if rd.y > 0.0 { t1 = min(t1, (520.0 - ro.y) / rd.y); }
        if t1 > t0 {
            t_rain = t0; let e = ro + rd * (t0 + (t1 - t0) * 0.3); let st = n2(vec3(e.x * 0.0011 + e.z * 0.0009, e.y * 0.0003, u.cam.w * 0.004)).x;
            let near = select((dot(ox, ox) - qb * qb / qa) / (rr * rr), 0.0, qb * qb / qa > dot(ox, ox)); let bb = 1.0 - near;
            a_rain = 1.0 - exp(-(t1 - t0) * 0.0017 * form.z * u.rain.w * (0.35 + st * 1.5) * bb * bb);
        }
    }
    let haze = mix(vec3(0.60, 0.66, 0.66), vec3(1.1, 0.80, 0.52), pow(max(dot(normalize(rd.xz + 1e-5), normalize(sun.xz)) * 0.5 + 0.5, 0.0), 2.2) * 0.6);
    var t = 2.0 + 6.0 * fract(sin(dot(vec2<f32>(px), vec2(12.99, 78.23))) * 43758.5); var tr = 1.0; var l = vec3(0.0); var rained = false;
    for (var i = 0u; i < u.tile.z; i++) {
        if t > 19000.0 || tr < 0.015 { break; }
        if !rained && t > t_rain { rained = true; l += tr * a_rain * mix(vec3(0.10, 0.14, 0.155), vec3(0.21, 0.255, 0.25), 1.0 - smoothstep(0.0, 500.0, (ro + rd * t).y)) * mix(0.8, 0.5, u.kind.w); tr *= 1.0 - a_rain; }
        let p = ro + rd * t;
        if p.y < -20.0 || (p.y > 4100.0 && rd.y > 0.0) { break; }
        let dc = cloud(p);
        if dc < 0.0 {
            let st = clamp(30.0 + t * 0.012, 30.0, 95.0); let a = 1.0 - exp(-min(-dc * 0.00035 + 0.0035, 0.022) * st);
            let hl = 130.0 + 130.0 * smoothstep(900.0, 1800.0, p.y); let lam = clamp((cloud(p + sun * hl) - dc) / hl * 0.86 + 0.12, 0.0, 1.0); let open = smoothstep(380.0, 1200.0, p.y);
            let amb = mix(vec3(0.060, 0.082, 0.086), vec3(0.150, 0.205, 0.285), open * 0.75 + 0.25 * smoothstep(1500.0, 3400.0, p.y));
            let warm = mix(vec3(1.10, 0.56, 0.27), vec3(1.22, 0.84, 0.53), smoothstep(700.0, 3000.0, p.y));
            var c = amb * (0.42 + 0.55 * lam) + warm * mix(1.0, 0.66, form.x) * pow(lam, 1.7) * mix(0.10, 0.72, open) * smoothstep(430.0, 620.0, p.y);
            c *= mix(0.62, 1.0, smoothstep(330.0, 440.0, p.y)) * mix(1.95, 1.0, smoothstep(470.0, 640.0, p.y)) * (1.0 + u.extra.y * 4.0);
            l += tr * a * mix(haze * 0.6, c, exp(-t * 0.000040)); tr *= 1.0 - a; t += st;
        } else { t += max(dc * 0.72, 3.0 + t * 0.0035); }
    }
    if !rained && t_rain < 19000.0 { l += tr * a_rain * vec3(0.20, 0.25, 0.27); tr *= 1.0 - a_rain; }
    textureStore(out_t, px, vec4(l, 1.0 - tr));
}
