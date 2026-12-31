//! Meshes that can be cut and broken, and the parts a building is made of. A corner's alpha names the texture sheet it uses.
use bevy::prelude::*;
use sim::{damage::{Class, Kind}, plan::rnd};

/// Texture sheet of a surface, and its color.
pub type Skin = (u8, [f32; 3]);
const SHINGLE: u8 = 0;
pub const WOOD: u8 = 3;
pub const PLAIN: u8 = 4;
pub const GLASS: u8 = 6;
/// Only a color.
pub const FLAT: u8 = 7;
/// Metres covered by one repeat of each sheet.
const SCALE: [f32; 8] = [2.0, 1.55, 1.2, 1.2, 2.5, 1.0, 3.0, 1.0];
const TRIM: Skin = (PLAIN, [0.78, 0.78, 0.75]);
pub const PLY: Skin = (WOOD, [1.25, 1.12, 0.92]);
pub const DRYWALL: Skin = (PLAIN, [0.72, 0.70, 0.65]);
const CONCRETE: Skin = (PLAIN, [0.36, 0.35, 0.33]);

#[derive(Clone, Copy, Debug)]
pub struct Corner { pub p: Vec3, pub n: Vec3, pub uv: Vec2 }
/// The part of a flat shape between two parallel planes.
pub fn clip(p: &[Corner], n: Vec3, lo: f32, hi: f32) -> Vec<Corner> {
    let side = |p: &[Corner], f: &dyn Fn(Vec3) -> f32| {
        let mut out = vec![];
        for k in 0..p.len() {
            let (a, b) = (p[k], p[(k + 1) % p.len()]);
            let (da, db) = (f(a.p), f(b.p));
            if da >= 0.0 { out.push(a); }
            if (da >= 0.0) != (db >= 0.0) { let t = da / (da - db); out.push(Corner { p: a.p.lerp(b.p, t), n: a.n.lerp(b.n, t), uv: a.uv.lerp(b.uv, t) }); }
        }
        out
    };
    let q = side(p, &|v| v.dot(n) - lo);
    if q.len() < 3 { return vec![]; }
    let q = side(&q, &|v| hi - v.dot(n));
    if q.len() < 3 { vec![] } else { q }
}

#[derive(Default, Clone)]
pub struct Geo { pub pos: Vec<[f32; 3]>, pub nor: Vec<[f32; 3]>, pub uv: Vec<[f32; 2]>, pub col: Vec<[f32; 4]>, pub idx: Vec<u32> }
impl Geo {
    /// Flat convex face seen from the side `n` points to. The texture runs along `u`.
    pub fn face(&mut self, p: &[Vec3], n: Vec3, u: Vec3, s: Skin) {
        let v = n.cross(u).normalize_or(Vec3::Y);
        let k = 1.0 / SCALE[s.0 as usize];
        self.with_uv(p, n, |q| [q.dot(u) * k, -q.dot(v) * k], s);
    }
    pub fn with_uv(&mut self, p: &[Vec3], n: Vec3, uv: impl Fn(Vec3) -> [f32; 2], s: Skin) {
        if p.len() < 3 { return; }
        let b = self.pos.len() as u32;
        for q in p { self.pos.push(q.to_array()); self.nor.push(n.to_array()); self.uv.push(uv(*q)); self.col.push([s.1[0], s.1[1], s.1[2], s.0 as f32 + 0.5]); }
        let turn = (1..p.len() - 1).map(|k| (p[k] - p[0]).cross(p[k + 1] - p[0])).sum::<Vec3>().dot(n) < 0.0;
        for k in 1..p.len() as u32 - 1 { if turn { self.idx.extend([b, b + k + 1, b + k]); } else { self.idx.extend([b, b + k, b + k + 1]); } }
    }
    /// A convex shape whose corners know their place in the picture.
    pub fn fan(&mut self, p: &[Corner], col: [f32; 4]) {
        let b = self.pos.len() as u32;
        for c in p { self.pos.push(c.p.to_array()); self.nor.push(c.n.to_array()); self.uv.push(c.uv.to_array()); self.col.push(col); }
        for k in 1..p.len() as u32 - 1 { self.idx.extend([b, b + k, b + k + 1]); }
    }
    /// Beam from a to b: `w` wide along `side`, `h` high along the third direction.
    pub fn bar(&mut self, a: Vec3, b: Vec3, side: Vec3, w: f32, h: f32, s: Skin) {
        let l = (b - a).normalize_or(Vec3::Y);
        let up = side.cross(l).normalize_or(Vec3::Y);
        let (x, y) = (side * w / 2.0, up * h / 2.0);
        for (c, n, e) in [(x, side, y), (-x, -side, y), (y, up, x), (-y, -up, x)] { self.face(&[a + c - e, b + c - e, b + c + e, a + c + e], n, l, s); }
        for (c, n) in [(a, -l), (b, l)] { self.face(&[c - x - y, c + x - y, c + x + y, c - x + y], n, side, s); }
    }
    pub fn block(&mut self, lo: Vec3, hi: Vec3, s: Skin) { let m = (lo + hi) / 2.0; self.bar(m.with_y(lo.y), m.with_y(hi.y), Vec3::X, hi.x - lo.x, hi.z - lo.z, s); }
    /// Round or square post, or a spire: `n` sides from radius r0 to r1.
    pub fn taper(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, n: usize, s: Skin) {
        let turn = if n == 4 { std::f32::consts::FRAC_PI_4 } else { 0.0 };
        let at = |c: Vec3, r: f32, k: usize| { let (s, q) = (turn + k as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); c + Vec3::new(s, 0.0, q) * r };
        for k in 0..n {
            let p = [at(a, r0, k), at(a, r0, k + 1), at(b, r1, k + 1), at(b, r1, k)];
            let out = ((p[0] + p[1]) / 2.0 - a).normalize();
            let l = b - a;
            let nn = (out * l.length() + l.normalize() * (r0 - r1)).normalize();
            self.face(&p, nn, (p[1] - p[0]).normalize(), s);
        }
        let ring: Vec<Vec3> = (0..n).map(|k| at(b, r1, k)).collect();
        if r1 > 0.05 { self.face(&ring, Vec3::Y, Vec3::X, s); }
    }
    /// Distant tree: a few leafy lumps on a trunk.
    pub fn far_tree(&mut self, c: Vec3, size: f32, kind: usize, seed: f32) {
        let (r, h, color) = [(4.0, 8.6, [0.070, 0.105, 0.028]), (3.6, 7.4, [0.095, 0.115, 0.024]), (1.7, 7.2, [0.035, 0.066, 0.026]), (2.4, 12.5, [0.080, 0.115, 0.036])][kind];
        let (low, s) = ([1.6, 1.5, 0.4, 2.2][kind], seed as f64 * 99.0);
        let at = |i: usize, j: usize| { let (a, v) = ((i % 6) as f32 / 6.0 * std::f32::consts::TAU + j as f32 * 0.5, j as f32 / 4.0); let w = if kind == 2 { [0.7, 1.0, 0.7, 0.36, 0.0][j] } else { [0.35, 0.95, 1.0, 0.68, 0.0][j] }; let k = r * w * (0.8 + 0.4 * rnd((i % 6) as f64, j as f64, s) as f32); c + size * Vec3::new(a.cos() * k, low + (h - low) * v, a.sin() * k) };
        let m = c + Vec3::Y * size * h * 0.5;
        for i in 0..6 { for j in 0..4 { let p = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]; let n = ((p[0] + p[1] + p[2] + p[3]) / 4.0 - m).normalize(); let shade = 0.75 + 0.5 * rnd(i as f64 * 3.0, j as f64, s) as f32; self.face(if j == 3 { &p[..3] } else { &p }, n, Vec3::X, (SHINGLE, color.map(|v| v * shade * 1.6))); } }
        self.taper(c, c + Vec3::Y * size * (low + 1.0), 0.2 * size, 0.15 * size, 3, (SHINGLE, [0.10, 0.075, 0.05]));
    }
    pub fn add(&mut self, o: &Geo, t: &Transform) {
        let b = self.pos.len() as u32;
        self.pos.extend(o.pos.iter().map(|p| t.transform_point(Vec3::from_array(*p)).to_array()));
        self.nor.extend(o.nor.iter().map(|n| (t.rotation * Vec3::from_array(*n)).to_array()));
        self.uv.extend(&o.uv); self.col.extend(&o.col); self.idx.extend(o.idx.iter().map(|i| i + b));
    }
    /// Breaks a large sheet or wall into jagged chunks, each with its middle.
    pub fn shatter(&self, seed: f32) -> Vec<(Geo, Vec3, Vec3)> {
        let ends = |g: &Geo| g.pos.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |r, p| (r.0.min(Vec3::from_array(*p)), r.1.max(Vec3::from_array(*p))));
        let (lo, hi) = ends(self);
        let size = hi - lo;
        let mut ax = [(size.x, Vec3::X), (size.y, Vec3::Y), (size.z, Vec3::Z)];
        ax.sort_by(|a, b| b.0.total_cmp(&a.0));
        let n = [ax[0].0, ax[1].0].map(|s| ((s / 1.5).round() as usize).clamp(1, 4));
        // each cut runs a little askew
        let plane = |k: usize| (ax[k].1 + ax[1 - k].1 * (0.35 * ((seed * 37.0 + k as f32 * 0.4).fract() - 0.5))).normalize();
        let (p0, p1) = (plane(0), plane(1));
        let span = |d: Vec3| self.pos.iter().map(|p| Vec3::from_array(*p).dot(d)).fold((1e9f32, -1e9f32), |r, v| (r.0.min(v), r.1.max(v)));
        let (s0, s1) = (span(p0), span(p1));
        let edge = |s: (f32, f32), k: usize, n: usize| if k == 0 { s.0 - 0.01 } else if k == n { s.1 + 0.01 } else { s.0 + (s.1 - s.0) * (k as f32 + 0.5 * ((seed * 91.0 + k as f32 * 0.618).fract() - 0.5)) / n as f32 };
        let mut out = vec![];
        for i in 0..n[0] { for j in 0..n[1] {
            let mut g = Geo::default();
            let mut k = 0;
            while k < self.idx.len() {
                // one stored face: a fan of triangles round its first corner
                let first = self.idx[k];
                let mut e = k;
                while e < self.idx.len() && self.idx[e] == first { e += 3; }
                let end = *self.idx[k..e].iter().max().unwrap() as usize + 1;
                k = e;
                let f = first as usize;
                let p: Vec<Corner> = (f..end).map(|k| Corner { p: Vec3::from_array(self.pos[k]), n: Vec3::from_array(self.nor[k]), uv: Vec2::from_array(self.uv[k]) }).collect();
                let q = clip(&p, p0, edge(s0, i, n[0]), edge(s0, i + 1, n[0]));
                let q = if q.len() < 3 { continue } else { clip(&q, p1, edge(s1, j, n[1]), edge(s1, j + 1, n[1])) };
                if q.len() < 3 { continue; }
                g.fan(&q, self.col[f]);
            }
            if g.pos.is_empty() { continue; }
            let (a, b) = ends(&g);
            let mid = (a + b) / 2.0;
            for p in &mut g.pos { *p = (Vec3::from_array(*p) - mid).to_array(); }
            out.push((g, mid, ((b - a) / 2.0).max(Vec3::splat(0.03))));
        } }
        out
    }
    pub fn mesh(self) -> Mesh {
        use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}};
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col).with_inserted_indices(Indices::U32(self.idx))
    }
}
#[derive(Clone)]
pub struct Piece { pub kind: Kind, pub at: Vec3, pub half: Vec3, pub out: Geo, pub inside: Geo }
#[derive(Clone)]
pub struct Blueprint { pub class: Class, pub pieces: Vec<Piece> }
impl Blueprint {
    pub fn put(&mut self, kind: Kind, out: Geo, inside: Geo) {
        let (mut lo, mut hi) = (Vec3::splat(1e9), Vec3::splat(-1e9));
        for p in out.pos.iter().chain(&inside.pos) { lo = lo.min(Vec3::from_array(*p)); hi = hi.max(Vec3::from_array(*p)); }
        if lo.x < 1e8 { self.pieces.push(Piece { kind, at: (lo + hi) / 2.0, half: ((hi - lo) / 2.0).max(Vec3::splat(0.02)), out, inside }); }
    }
}
/// A floor on its foundation, seen once the walls are gone.
pub fn slab(b: &mut Blueprint, hx: f32, hz: f32, h: f32, floor: Skin) {
    let (mut g, mut i) = (Geo::default(), Geo::default());
    g.block(Vec3::new(-hx - 0.03, -0.3, -hz - 0.03), Vec3::new(hx + 0.03, h - 0.01, hz + 0.03), CONCRETE);
    i.face(&[Vec3::new(-hx, h, -hz), Vec3::new(hx, h, -hz), Vec3::new(hx, h, hz), Vec3::new(-hx, h, hz)], Vec3::Y, Vec3::X, floor);
    i.add(&g, &Transform::IDENTITY);
    b.put(Kind::Slab, Geo::default(), i);
}
/// Partition walls: only seen once the outside is open.
pub fn rooms(b: &mut Blueprint, hx: f32, hz: f32, y: f32, h: f32, paint: [f32; 3]) {
    let mut run = |a: Vec3, c: Vec3| {
        let (d, l) = ((c - a).normalize(), a.distance(c));
        let n = (l / 2.1).round().max(1.0) as usize;
        let side = d.cross(Vec3::Y);
        for k in 0..n {
            if n > 2 && k == 1 { continue; } // doorway
            let mut i = Geo::default();
            let (p, q) = (a + d * l * k as f32 / n as f32, a + d * l * (k + 1) as f32 / n as f32);
            i.bar((p + q) / 2.0, (p + q) / 2.0 + Vec3::Y * h, d, l / n as f32, 0.12, (PLAIN, paint));
            i.bar((p + q) / 2.0 + side * 0.07, (p + q) / 2.0 + side * 0.07 + Vec3::Y * 0.1, d, l / n as f32, 0.015, TRIM);
            b.put(Kind::Inner, Geo::default(), i);
        }
    };
    let v = |x: f32, z: f32| Vec3::new(x, y, z);
    run(v(-hx + 0.2, -hz * 0.08), v(hx - 0.2, -hz * 0.08));
    run(v(-hx * 0.3, -hz + 0.2), v(-hx * 0.3, -hz * 0.08));
    run(v(hx * 0.32, -hz + 0.2), v(hx * 0.32, hz * 0.55));
}