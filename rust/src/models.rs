//! The buildings: real models from Sketchfab, each in three levels of detail, cut into parts the wind can tear off one by one.
use crate::build::{clip, rooms, slab, Blueprint, Corner, Geo, DRYWALL, FLAT, GLASS, PLY, WOOD};
use bevy::{asset::RenderAssetUsages, image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor}, platform::collections::HashMap, prelude::*, render::render_resource::*};
use sim::{damage::{Class, Kind}, plan::Lot};
use std::sync::LazyLock;

pub struct Model { pub name: &'static str, pub lo: Vec3, pub hi: Vec3, pub looks: [Geo; 3] }
#[cfg(not(target_arch = "wasm32"))]
static FILES: (&[u8], &[u8]) = (include_bytes!("../assets/town/models.bin"), include_bytes!("../assets/town/sheets.bin"));
// a page fetches these two on its own, with a progress bar
#[cfg(target_arch = "wasm32")]
static GIVEN: std::sync::OnceLock<(Vec<u8>, Vec<u8>)> = std::sync::OnceLock::new();
#[cfg(target_arch = "wasm32")]
pub fn give(models: Vec<u8>, sheets: Vec<u8>) { let _ = GIVEN.set((models, sheets)); }
fn files() -> (&'static [u8], &'static [u8]) {
    #[cfg(not(target_arch = "wasm32"))]
    return FILES;
    #[cfg(target_arch = "wasm32")]
    return GIVEN.get().map(|f| (&f.0[..], &f.1[..])).expect("the page gives the files first");
}
pub static MODELS: LazyLock<Vec<Model>> = LazyLock::new(load);

struct Reader(usize);
impl Reader {
    fn take(&mut self, n: usize) -> &'static [u8] { self.0 += n; &files().0[self.0 - n..self.0] }
    fn int(&mut self) -> usize { u32::from_le_bytes(self.take(4).try_into().unwrap()) as usize }
    fn float(&mut self) -> f32 { f32::from_le_bytes(self.take(4).try_into().unwrap()) }
    fn place(&mut self) -> Vec3 { Vec3::new(self.float(), self.float(), self.float()) }
}
fn load() -> Vec<Model> {
    let mut r = Reader(0);
    let cut = cut_out();
    let linear: Vec<f32> = (0..256).map(|v| (v as f32 / 255.0).powf(2.2)).collect();
    (0..r.int()).map(|_| {
        let n = r.take(1)[0] as usize;
        let name = std::str::from_utf8(r.take(n)).unwrap();
        let (lo, hi) = (r.place(), r.place());
        let looks = [0; 3].map(|_| {
            let (n, m) = (r.int(), r.int());
            let mut g = Geo::default();
            for _ in 0..n {
                g.pos.push(r.place().to_array());
                let k = r.take(4);
                g.nor.push([k[0], k[1], k[2]].map(|v| v as i8 as f32 / 127.0));
                g.uv.push([r.float(), r.float()]);
                let c = r.take(4);
                // 4: a color without a picture
                let code = if c[3] == 4 { FLAT } else { c[3] };
                g.col.push([linear[c[0] as usize], linear[c[1] as usize], linear[c[2] as usize], code as f32 + 0.5 + if code > 7 && cut[code as usize - 2] { 256.0 } else { 0.0 }]);
            }
            g.idx = (0..m).map(|_| r.int() as u32).collect();
            g
        });
        Model { name, lo, hi, looks }
    }).collect()
}
/// Which sheets have holes in them.
fn cut_out() -> Vec<bool> {
    let sheets = files().1;
    let int = |k: usize| u32::from_le_bytes(sheets[k..k + 4].try_into().unwrap()) as usize;
    let mut at = 4;
    (0..int(0)).map(|_| { let k = int(at); at += 12 + int(at + 4) + int(at + 8); k == 1 }).collect()
}
/// What each lot can hold. The second number is how common it is; landmarks (0) stand once in a town.
const HOUSES: [(&str, f64); 20] = [("bungalow", 1.0), ("brickhouse", 1.0), ("football", 0.9), ("suburb", 0.8), ("duplex", 0.6), ("country", 1.0), ("oldwood", 0.6), ("amstyle", 0.8), ("simple", 0.8), ("modernfarm", 0.5), ("lodge", 0.6), ("ranch", 1.2), ("gabled", 0.6), ("cape1", 0.5), ("cape2", 0.5), ("cape3", 0.5), ("cape4", 0.5), ("cape5", 0.5), ("cape6", 0.5), ("cape7", 0.5)];
const SHOPS: [(&str, f64); 18] = [("store", 1.0), ("brick", 1.0), ("generalstore", 0.5), ("commercial", 0.7), ("mill", 0.6), ("diner", 0.4), ("workshop", 0.8), ("hall2", 0.5), ("carwash", 0.3), ("softdrink", 0.3), ("washington", 0.4), ("postoffice", 0.0), ("medical", 0.0), ("motel", 0.2), ("westchurch", 0.0), ("townhall", 0.0), ("police", 0.0), ("fire", 0.0)];
const BIG: [(&str, f64); 17] = [("super", 0.8), ("washington", 0.7), ("factory", 0.5), ("sheds", 1.0), ("hall1", 1.0), ("hall2", 0.8), ("motel", 0.4), ("school", 0.0), ("garypost", 0.0), ("church", 0.0), ("station", 0.0), ("police", 0.0), ("fire", 0.0), ("townhall", 0.0), ("medical", 0.0), ("carwash", 0.4), ("softdrink", 0.3)];
fn choices(lot: Lot) -> &'static [(&'static str, f64)] {
    match lot {
        Lot::House => &HOUSES, Lot::Shop => &SHOPS, Lot::Big => &BIG,
        Lot::Garage => &[("garage1", 1.0), ("garage2", 1.0), ("metalshed", 0.25)],
        Lot::Barn => &[("barn", 1.0), ("barn2", 1.0), ("barn3", 1.0)],
        Lot::Farmhouse => &[("country", 1.0), ("modernfarm", 0.7), ("ranch", 0.8), ("football", 0.6), ("lodge", 0.6)],
        Lot::Gas => &[("gas", 1.0)],
    }
}
/// Picks a model for a lot, and how much to stretch it. `used` says how many of it already stand near by, and in this town.
pub fn choose(lot: Lot, (w, d): (f64, f64), r: impl Fn(f64) -> f64, used: impl Fn(usize) -> (f64, f64)) -> (usize, Vec3) {
    let mut best = (f64::MAX, 0, Vec3::ONE);
    for (n, &(name, common)) in choices(lot).iter().enumerate() {
        let Some(i) = MODELS.iter().position(|m| m.name == name) else { continue };
        let size = (MODELS[i].hi - MODELS[i].lo).as_dvec3();
        let (kx, kz) = (w / size.x, d / size.z);
        let range = match lot { Lot::Garage => (0.75, 1.15), Lot::Gas => (1.0, 1.0), _ => (0.84, 1.22) };
        let k = (kx * kz).sqrt().clamp(range.0, range.1);
        // sides may differ a little from each other
        let (sx, sz) = (kx.clamp(k * 0.88, k * 1.12), kz.clamp(k * 0.86, k * 1.2));
        let miss = (size.x * sx / w).ln().abs() * if size.x * sx > w { 2.4 } else { 1.0 } + (size.z * sz / d).ln().abs() * if size.z * sz > d { 2.0 } else { 0.8 };
        let (near, town) = used(i);
        let cost = miss * 2.2 + near * 1.6 + if common == 0.0 { town * 9.0 + 0.1 } else { 0.35 / common } + r(50.0 + n as f64) * 1.1;
        if cost < best.0 { best = (cost, i, Vec3::new(sx as f32, k as f32, sz as f32)); }
    }
    let flip = matches!(lot, Lot::House | Lot::Farmhouse | Lot::Garage) && r(90.0) < 0.5;
    // a few sizes instead of endless ones, so buildings share their parts
    best.2 = (best.2 * 12.0).round() / 12.0;
    (best.1, if flip { best.2 * Vec3::new(-1.0, 1.0, 1.0) } else { best.2 })
}
pub fn class(name: &str, r: f64) -> Class {
    match name {
        "store" | "brick" | "washington" | "church" | "fire" | "garypost" | "school" | "mill" | "postoffice" | "commercial" | "townhall" | "medical" | "softdrink" | "police" | "factory" | "station" | "super" | "carwash" | "generalstore" => Class::Masonry,
        "barn" | "barn2" | "barn3" | "shed" | "metalshed" | "sheds" | "hall1" | "hall2" | "workshop" => Class::Barn,
        "garage1" | "garage2" | "oldwood" | "westchurch" => Class::Weak,
        "modernfarm" | "gabled" | "suburb" => Class::Strong,
        "brickhouse" | "duplex" => if r < 0.6 { Class::Strong } else { Class::Typical },
        _ => if r < 0.3 { Class::Weak } else if r < 0.8 { Class::Typical } else { Class::Strong },
    }
}
/// The same model at the same size is only cut up once, however many stand in town.
pub fn shared(i: usize, scale: Vec3, class: Class) -> std::sync::Arc<Blueprint> {
    type Key = (usize, IVec3, u8);
    static CUT: LazyLock<std::sync::Mutex<HashMap<Key, std::sync::Arc<Blueprint>>>> = LazyLock::new(default);
    let key = (i, (scale * 1000.0).round().as_ivec3(), class as u8);
    let mut all = CUT.lock().unwrap();
    // those no ruin uses any more make room
    if all.len() > 60 { all.retain(|_, b| std::sync::Arc::strong_count(b) > 1); }
    all.entry(key).or_insert_with(|| std::sync::Arc::new(blueprint(i, scale, class))).clone()
}
/// Cuts a model into roof sheets, wall panels, gables, windows and porches, with boards, plaster, rooms and a floor behind them.
pub fn blueprint(i: usize, scale: Vec3, class: Class) -> Blueprint {
    let m = &MODELS[i];
    let g = &m.looks[if crate::LIGHT { 1 } else { 0 }];
    let at = |k: u32| { let k = k as usize; Corner { p: Vec3::from_array(g.pos[k]) * scale, n: (Vec3::from_array(g.nor[k]) * scale.signum()).normalize_or(Vec3::Y), uv: Vec2::from_array(g.uv[k]) } };
    let tris: Vec<_> = g.idx.as_chunks::<3>().0.iter().map(|t| {
        let c = t.map(at);
        let cross = (c[1].p - c[0].p).cross(c[2].p - c[0].p);
        let n = cross.normalize_or(Vec3::Y);
        (c, if n.dot(c[0].n + c[1].n + c[2].n) < 0.0 { -n } else { n }, cross.length() / 2.0, g.col[t[0] as usize])
    }).collect();
    // the height where most of the roof begins
    let mut tops: Vec<(f32, f32)> = tris.iter().filter(|t| t.1.y > 0.3).map(|t| ((t.0[0].p.y + t.0[1].p.y + t.0[2].p.y) / 3.0, t.2)).filter(|t| t.0 > 1.9).collect();
    tops.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = tops.iter().map(|t| t.1).sum::<f32>() * 0.18;
    let mut sum = 0.0;
    let eave = tops.iter().find(|t| { sum += t.1; sum > half }).map_or(3.0, |t| t.0);
    let size = (m.hi - m.lo) * scale.abs();
    // bigger buildings come apart in bigger sheets
    let step = (size.x * size.z / 60.0).sqrt().clamp(2.3, 4.2);
    let cell = Vec3::new(step, 2.7, step);
    let mut parts: HashMap<(u8, IVec3), (Geo, Geo)> = HashMap::default();
    let heart = (m.hi + m.lo) * scale / 2.0;
    let mut put = |kind: Kind, poly: &[Corner], n: Vec3, col: [f32; 4]| {
        let mid = poly.iter().map(|c| c.p).sum::<Vec3>() / poly.len() as f32;
        let mut key = (mid / cell).floor().as_ivec3();
        if matches!(kind, Kind::Cover | Kind::Porch | Kind::Slab) { key.y = 0; }
        parts.entry((kind as u8, key)).or_default().0.fan(poly, col);
        let area: f32 = (1..poly.len() - 1).map(|k| (poly[k].p - poly[0].p).cross(poly[k + 1].p - poly[0].p).length() / 2.0).sum();
        if area < 0.05 { return; }
        let back = |by: f32| poly.iter().map(|c| c.p - n * by).collect::<Vec<_>>();
        let side = if n.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(n).normalize() };
        if kind == Kind::Cover && n.y > 0.3 { let g = &mut parts.entry((Kind::Deck as u8, key)).or_default().1; g.face(&back(0.10), n, side, PLY); }
        if matches!(kind, Kind::Wall | Kind::Gable) { let g = &mut parts.entry((kind as u8, key)).or_default().1; // always on the inside, whichever way the model's wall faces
            let way = if n.with_y(0.0).dot(mid - heart) < 0.0 { -1.0 } else { 1.0 };
            g.face(&back(0.13 * way), -n * way, side, if class == Class::Barn { (WOOD, [0.8, 0.7, 0.55]) } else { DRYWALL }); }
    };
    for (c, n, _, col) in &tris {
        let (lo, hi) = (c[0].p.min(c[1].p).min(c[2].p), c[0].p.max(c[1].p).max(c[2].p));
        let y = (lo.y + hi.y) / 2.0;
        let kind = if col[3] as u32 == GLASS as u32 { Kind::Glass } else if hi.y < 0.75 || (n.y.abs() > 0.3 && y < 1.3) { Kind::Slab } else if n.y.abs() > 0.3 { if hi.y < eave - 0.5 { Kind::Porch } else { Kind::Cover } } else if y > eave + 0.5 && class != Class::Masonry { Kind::Gable } else { Kind::Wall };
        let mut polys = vec![c.to_vec()];
        for (axis, a) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
            if hi[axis] - lo[axis] < cell[axis] * 0.75 || (axis == 1 && matches!(kind, Kind::Cover | Kind::Porch | Kind::Slab)) { continue; }
            let (from, to) = ((lo[axis] / cell[axis]).floor() as i32, (hi[axis] / cell[axis]).ceil() as i32);
            polys = polys.iter().flat_map(|p| (from..to).map(|k| clip(p, a, k as f32 * cell[axis], (k + 1) as f32 * cell[axis])).filter(|p| p.len() > 2).collect::<Vec<_>>()).collect();
        }
        for p in &polys { put(kind, p, *n, *col); }
    }
    let mut b = Blueprint { class, pieces: vec![] };
    let mut all: Vec<_> = parts.into_iter().collect();
    all.sort_by_key(|(k, _)| (k.0, k.1.to_array()));
    const KINDS: [Kind; 9] = [Kind::Cover, Kind::Glass, Kind::Porch, Kind::Chimney, Kind::Deck, Kind::Gable, Kind::Wall, Kind::Inner, Kind::Slab];
    for ((k, _), (out, inside)) in all { b.put(KINDS[k as usize], out, inside); }
    let mid = (m.hi + m.lo) * scale / 2.0;
    if m.name != "gas" && mid.xz().length() < 3.0 {
        let (hx, hz) = (size.x * 0.42, size.z * 0.40);
        slab(&mut b, hx, hz, 0.14, (WOOD, [0.62, 0.45, 0.30]));
        if class != Class::Barn {
            let paint = [[0.62, 0.60, 0.52], [0.45, 0.55, 0.60], [0.66, 0.55, 0.42], [0.50, 0.58, 0.45]][i % 4];
            rooms(&mut b, hx, hz, 0.14, 2.5, paint);
            // an upper floor
            if eave > 4.4 {
                let (nx, nz) = ((hx * 2.0 / 2.4).ceil() as i32, (hz * 2.0 / 2.4).ceil() as i32);
                for x in 0..nx { for z in 0..nz {
                    let (w, d) = (hx * 2.0 / nx as f32, hz * 2.0 / nz as f32);
                    let a = Vec3::new(-hx + x as f32 * w, 2.72, -hz + z as f32 * d);
                    let mut f = Geo::default();
                    f.block(a, a + Vec3::new(w, 0.06, d), PLY);
                    b.put(Kind::Inner, Geo::default(), f);
                } }
            }
        }
    }
    b
}

/// Pixels along the side of a sheet.
const N: u32 = if crate::LIGHT { 512 } else { 1024 };
/// Every picture the buildings use, in one stacked texture. Alpha is roughness for the first six; then it is 0 where a sheet is cut out or a window is dark.
pub fn sheets(packed: bool) -> Image {
    let sheets = files().1;
    let int = |k: usize| u32::from_le_bytes(sheets[k..k + 4].try_into().unwrap()) as usize;
    let mut at = 4;
    let list: Vec<_> = (0..int(0)).map(|_| { let (a, b) = (int(at + 4), int(at + 8)); let s = at + 12; at = s + a + b; (&sheets[s..s + a], &sheets[s + a..s + a + b]) }).collect();
    let one = |(a, b): &(&[u8], &[u8])| {
        let open = |d: &[u8]| { let i = image::load_from_memory_with_format(d, image::ImageFormat::Jpeg).unwrap(); if i.width() == N && i.height() == N { i } else { i.resize_exact(N, N, image::imageops::FilterType::Triangle) } };
        let mut c = open(a).to_rgba8();
        if !b.is_empty() { for (p, q) in c.pixels_mut().zip(open(b).to_luma8().pixels()) { p.0[3] = q.0[0]; } }
        let mut out = vec![];
        crate::ground::mips(c.into_raw(), N as usize, true, &mut out);
        if packed { squeeze(&out) } else { out }
    };
    #[cfg(target_arch = "wasm32")]
    let done: Vec<Vec<u8>> = list.iter().map(one).collect();
    #[cfg(not(target_arch = "wasm32"))]
    let done = {
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![vec![]; list.len()]);
    std::thread::scope(|s| for _ in 0..cores { s.spawn(|| loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if k >= list.len() { return; }
        let d = one(&list[k]);
        done.lock().unwrap()[k] = d;
    }); });
    done.into_inner().unwrap() };
    let format = if packed { TextureFormat::Bc3RgbaUnormSrgb } else { TextureFormat::Rgba8UnormSrgb };
    let mut im = Image::new_uninit(Extent3d { width: N, height: N, depth_or_array_layers: list.len() as u32 }, TextureDimension::D2, format, RenderAssetUsages::RENDER_WORLD);
    im.data = Some(done.concat());
    im.texture_descriptor.mip_level_count = N.ilog2() + 1;
    im.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    im.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, anisotropy_clamp: 8, ..default() });
    im
}
/// Packs a picture and its smaller versions into 4x4 blocks, a quarter of the size.
fn squeeze(px: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(px.len() / 4 + 64);
    let (mut n, mut from) = (N as usize, 0);
    loop {
        for by in 0..n.div_ceil(4) { for bx in 0..n.div_ceil(4) {
            let t: [[u8; 4]; 16] = std::array::from_fn(|k| { let (x, y) = ((bx * 4 + k % 4).min(n - 1), (by * 4 + k / 4).min(n - 1)); let i = from + (y * n + x) * 4; [px[i], px[i + 1], px[i + 2], px[i + 3]] });
            let (a0, a1) = t.iter().fold((0, 255), |r: (u8, u8), p| (r.0.max(p[3]), r.1.min(p[3])));
            let mut bits = 0u64;
            if a0 > a1 { for (k, p) in t.iter().enumerate() { let v = ((a0 - p[3]) as u32 * 14 + (a0 - a1) as u32) / ((a0 - a1) as u32 * 2); bits |= [0u64, 2, 3, 4, 5, 6, 7, 1][v.min(7) as usize] << (k * 3); } }
            out.extend([a0, a1]); out.extend(&bits.to_le_bytes()[..6]);
            // the two end colors lie along the direction in which the block varies most
            let mean: [f32; 3] = std::array::from_fn(|c| t.iter().map(|p| p[c] as f32).sum::<f32>() / 16.0);
            let mut axis = [1.0f32, 1.0, 1.0];
            for _ in 0..4 { let mut s = [0f32; 3]; for p in &t { let d: f32 = (0..3).map(|c| (p[c] as f32 - mean[c]) * axis[c]).sum(); for c in 0..3 { s[c] += d * (p[c] as f32 - mean[c]); } } let l = s.iter().map(|v| v * v).sum::<f32>().sqrt(); if l < 1e-3 { break; } axis = s.map(|v| v / l); }
            let l = axis.iter().map(|v| v * v).sum::<f32>().sqrt(); let axis = axis.map(|v| v / l);
            let along = |p: &[u8; 4]| (0..3).map(|c| (p[c] as f32 - mean[c]) * axis[c]).sum::<f32>();
            let (lo, hi) = t.iter().map(along).fold((0f32, 0f32), |r, v| (r.0.min(v), r.1.max(v)));
            let (lo, hi) = (lo + (hi - lo) / 24.0, hi - (hi - lo) / 24.0);
            let pack = |v: f32| { let q: [u16; 3] = std::array::from_fn(|c| { let m = if c == 1 { 63.0 } else { 31.0 }; ((mean[c] + axis[c] * v).clamp(0.0, 255.0) / 255.0 * m).round() as u16 }); q[0] << 11 | q[1] << 5 | q[2] };
            let (mut c0, mut c1) = (pack(hi), pack(lo));
            let turn = c0 < c1;
            if turn { std::mem::swap(&mut c0, &mut c1); }
            let mut bits = 0u32;
            if c0 != c1 { for (k, p) in t.iter().enumerate() { let mut v = ((hi - along(p)) / (hi - lo).max(1e-3) * 3.0).round().clamp(0.0, 3.0) as usize; if turn { v = 3 - v; } bits |= [0u32, 2, 3, 1][v] << (k * 2); } }
            out.extend(c0.to_le_bytes()); out.extend(c1.to_le_bytes()); out.extend(bits.to_le_bytes());
        } }
        from += n * n * 4;
        if n == 1 { return out; }
        n /= 2;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_model_comes_apart() {
        for (i, m) in MODELS.iter().enumerate() {
            let t = std::time::Instant::now();
            let c = class(m.name, 0.5);
            let b = blueprint(i, Vec3::new(-1.1, 1.0, 0.95), c);
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            let items: Vec<_> = b.pieces.iter().map(|p| (p.kind, p.at.as_dvec3())).collect();
            let mut f = sim::damage::Frame::new(c, 3, &items);
            let left = |mph: f64, f: &mut sim::damage::Frame| { for _ in 0..300 { f.step(sim::glam::DVec3::X * mph, 1.0 / 15.0); } [Kind::Cover, Kind::Wall].map(|k| (f.left(k) * 100.0) as i32) };
            let (a, b2, c2) = (left(75.0, &mut f), left(120.0, &mut f), left(230.0, &mut f));
            println!("{:12} {:?} parts {:3} tris {:6} {ms:5.1} ms  roof/walls left at 75 mph {a:?}, 120 mph {b2:?}, 230 mph {c2:?}", m.name, c, b.pieces.len(), b.pieces.iter().map(|p| p.out.idx.len() / 3).sum::<usize>());
            assert!(b.pieces.iter().all(|p| p.at.is_finite()) && b.pieces.len() > 5);
            assert!(a[1] > 90 && c2[0] < 20, "{} {a:?} {c2:?}", m.name);
        }
    }
    #[test]
    fn every_lot_finds_a_building() {
        for (lot, w, d) in [(Lot::House, 9.0, 7.0), (Lot::House, 13.0, 17.0), (Lot::Shop, 8.0, 35.0), (Lot::Big, 95.0, 63.0), (Lot::Garage, 6.0, 7.0), (Lot::Barn, 11.0, 17.0), (Lot::Farmhouse, 13.0, 10.0), (Lot::Gas, 16.0, 10.0)] {
            let mut seen = std::collections::BTreeMap::new();
            for s in 0..200 { let (i, _) = choose(lot, (w, d), |k| sim::plan::rnd(s as f64, k, 1.0), |_| (0.0, 0.0)); *seen.entry(MODELS[i].name).or_insert(0) += 1; }
            println!("{lot:?} {w}x{d}: {seen:?}");
        }
    }
}
