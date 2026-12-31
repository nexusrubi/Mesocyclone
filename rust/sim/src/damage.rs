//! How buildings come apart. Limits follow the Enhanced Fujita scale's damage tables: the wind (3-second gust, mph) at which each part of a
//! building usually fails, shifted by how well that building was put together.
use crate::storm::Rng;
use glam::DVec3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind { Cover, Glass, Porch, Chimney, Deck, Gable, Wall, Inner, Slab }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class { Weak, Typical, Strong, Masonry, Barn, Canopy }
impl Class {
    pub fn name(self) -> &'static str { ["Old, poorly anchored", "Typical", "Well built, strapped roof", "Brick shop", "Barn", "Open canopy"][self as usize] }
    /// Expected failure wind of a part, mph.
    pub fn limit(self, k: Kind) -> f64 {
        let typical = match k { Kind::Cover => 88.0, Kind::Glass => 98.0, Kind::Porch => 95.0, Kind::Chimney => 116.0, Kind::Deck => 122.0, Kind::Gable => 124.0, Kind::Wall => 143.0, Kind::Inner => 172.0, Kind::Slab => 9999.0 };
        match (self, k) {
            (_, Kind::Slab) => typical,
            (Class::Weak, _) => typical * 0.88,
            (Class::Typical, _) => typical,
            (Class::Strong, Kind::Cover) => 96.0,
            (Class::Strong, _) => typical * 1.15,
            (Class::Masonry, Kind::Glass) => 90.0,
            (Class::Masonry, Kind::Cover) => 86.0,
            (Class::Masonry, Kind::Deck | Kind::Gable) => 119.0,
            (Class::Masonry, _) => 152.0,
            (Class::Barn, Kind::Cover | Kind::Glass) => 78.0,
            (Class::Barn, Kind::Deck | Kind::Gable | Kind::Porch) => 92.0,
            (Class::Barn, _) => 104.0,
            (Class::Canopy, _) => 100.0,
        }
    }
}
/// EF rating of a wind speed.
pub fn ef(mph: f64) -> Option<u8> { [65.0, 86.0, 111.0, 136.0, 166.0, 201.0].iter().rposition(|&v| mph >= v).map(|k| k as u8) }

#[derive(Clone, Copy, Debug)]
pub struct Part { pub kind: Kind, pub at: DVec3, pub gone: bool, limit: f64, strain: f64, tough: f64, edge: bool, on: [u16; 4], held: u8 }
const NONE: u16 = u16::MAX;
#[derive(Clone, Debug)]
pub struct Frame { pub parts: Vec<Part>, pub class: Class, open: bool }
impl Frame {
    /// `items` are the parts in the building's own space: kind and centre.
    pub fn new(class: Class, seed: u64, items: &[(Kind, DVec3)]) -> Self {
        let mut r = Rng::new(seed);
        let quality = r.between((0.94, 1.07));
        let (mut lo, mut hi) = (DVec3::splat(1e9), DVec3::splat(-1e9));
        for (_, p) in items { lo = lo.min(*p); hi = hi.max(*p); }
        let parts = items.iter().map(|&(kind, at)| {
            // each part rests on the nearest parts that carry it
            let carries = |k: Kind, p: DVec3| match kind {
                Kind::Cover => k == Kind::Deck,
                Kind::Deck | Kind::Gable | Kind::Chimney => k == Kind::Wall,
                Kind::Wall | Kind::Inner => k == kind && p.y < at.y - 1.5 && (p - at).with_y(0.0).length() < 1.6,
                Kind::Glass => (k == Kind::Wall || k == Kind::Gable) && (p.y - at.y).abs() < 1.6,
                _ => false,
            };
            let mut near: Vec<(f64, u16)> = items.iter().enumerate().filter(|(_, (k, p))| carries(*k, *p)).map(|(n, (_, p))| ((*p - at).with_y(0.0).length(), n as u16)).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let want = match kind { Kind::Deck | Kind::Gable => 4, _ => 1 };
            let mut on = [NONE; 4];
            for (slot, n) in on.iter_mut().zip(near.iter().take(want)) { *slot = n.1; }
            let edge = (at.x - lo.x).min(hi.x - at.x) < 1.6 || (at.z - lo.z).min(hi.z - at.z) < 1.6;
            Part { kind, at, gone: false, limit: class.limit(kind) * 1.06 * quality * r.between((0.90, 1.12)), strain: 0.0, tough: r.between((0.15, 1.0)), edge, on, held: on.iter().filter(|&&n| n != NONE).count() as u8 }
        }).collect();
        Frame { parts, class, open: false }
    }
    /// Lowest wind that could do anything here.
    pub fn weakest(&self) -> f64 { self.parts.iter().filter(|p| !p.gone).map(|p| p.limit * 0.86).fold(9999.0, f64::min) }
    pub fn left(&self, k: Kind) -> f64 { let (n, a) = self.parts.iter().filter(|p| p.kind == k).fold((0, 0), |(n, a), p| (n + !p.gone as u32, a + 1)); if a == 0 { 1.0 } else { n as f64 / a as f64 } }
    /// Wind in the building's own space, mph. Returns the parts that let go now.
    pub fn step(&mut self, wind: DVec3, dt: f64) -> Vec<usize> {
        let v = wind.length();
        let way = wind / v.max(0.1);
        let mut out = vec![];
        for n in 0..self.parts.len() {
            let p = self.parts[n];
            if p.gone || p.kind == Kind::Slab { continue; }
            // resting on nothing: it comes down
            let standing = p.on.iter().filter(|&&k| k != NONE && !self.parts[k as usize].gone).count();
            let fallen = p.held > 0 && standing * 4 < p.held as usize * 2;
            // roof edges and the windward side are hit hardest; once a window goes, the air inside pushes up and out
            let roof = matches!(p.kind, Kind::Cover | Kind::Deck);
            let k = if roof && p.edge { 0.95 } else { 1.0 } * if !roof && p.at.normalize_or_zero().dot(way) < -0.3 { 0.97 } else { 1.0 } * if self.open && !matches!(p.kind, Kind::Cover | Kind::Glass) { 0.96 } else { 1.0 };
            let over = v / (p.limit * k);
            // it takes a moment even in the worst wind: parts go one after another
            let load = (over * over - 1.0).max(0.0) * 3.5;
            self.parts[n].strain += load / (1.0 + load * 1.6) * dt + if fallen { 1.6 * dt } else { 0.0 };
            if self.parts[n].strain >= p.tough {
                self.parts[n].gone = true;
                self.open |= p.kind == Kind::Glass || p.kind == Kind::Wall;
                out.push(n);
            }
        }
        out
    }
    /// Something heavy hits the building at a point: parts within reach are strained at once.
    pub fn strike(&mut self, at: DVec3, energy: f64) {
        for p in &mut self.parts {
            let d = p.at.distance(at);
            if d < 2.6 && !p.gone && p.kind != Kind::Slab { p.strain += energy * (1.0 - d / 2.6) * if p.kind == Kind::Glass { 6.0 } else { 1.0 }; }
        }
    }
    /// What a survey team would write down.
    pub fn verdict(&self) -> &'static str {
        let (c, g, d, w, i) = (self.left(Kind::Cover), self.left(Kind::Glass), self.left(Kind::Deck), self.left(Kind::Wall), self.left(Kind::Inner));
        if w < 0.12 && i < 0.3 { "Swept to the slab" } else if w < 0.45 { "Only inner rooms left" } else if w < 0.9 { "Walls collapsed" } else if d < 0.75 { "Roof torn off" } else if d < 0.98 || c < 0.8 { "Roof damaged" } else if g < 0.95 || c < 0.99 { "Shingles and windows lost" } else { "Standing" }
    }
}

/// A piece of wreckage (or a car) in the wind. Metres and seconds.
#[derive(Clone, Debug)]
pub struct Body { pub pos: DVec3, pub vel: DVec3, pub q: glam::DQuat, pub om: DVec3, pub half: DVec3, /** Side area over mass, m2/kg. */ pub sail: f64, pub still: f64, pub seed: f64, pub mass: f64 }
impl Body {
    /// `wind` in m/s; `lift` is the tornado's updraft here, m/s.
    pub fn step(&mut self, wind: DVec3, ground: f64, dt: f64) {
        if self.still > 0.6 {
            // lies there until the wind can pick it up again
            if 0.61 * wind.length_squared() * self.sail * 0.55 < 9.81 * (0.75 + self.seed) { return; }
            self.still = 0.0;
        }
        let r = wind - self.vel;
        let n = self.q * DVec3::Y;
        // a tumbling sheet: drag along the wind, and lift that swings as it turns
        let push = (0.61 * r.length() * self.sail).min(0.5 / dt);
        let sheet = 1.0 - self.half.min_element() / self.half.max_element();
        let mut a = r * push * 0.75 + DVec3::Y * (r.with_y(0.0).length_squared() * 0.61 * self.sail * 0.42 * sheet * n.y.abs() * (0.5 + self.seed)).min(26.0);
        a.y -= 9.81;
        self.vel += a * dt;
        let spin = r.length() * 0.10 / self.half.max_element().max(0.4);
        self.om += (n.cross(r.normalize_or_zero()) * spin * 2.0 + DVec3::new(self.seed - 0.5, 0.3, 0.7 - self.seed) * spin - self.om * 0.9) * dt;
        self.pos += self.vel * dt;
        self.q = (glam::DQuat::from_scaled_axis(self.om * dt) * self.q).normalize();
        let axes = [self.q * DVec3::X, self.q * DVec3::Y, self.q * DVec3::Z];
        let reach = axes[0].y.abs() * self.half.x + axes[1].y.abs() * self.half.y + axes[2].y.abs() * self.half.z;
        let deep = ground + reach - self.pos.y;
        if deep > 0.0 {
            self.pos.y += deep;
            if self.vel.y < 0.0 { self.vel.y *= -0.22; }
            let flat = self.vel.with_y(0.0);
            self.vel -= flat * (9.81 * 0.62 * dt / flat.length().max(0.01)).min(1.0);
            // settles onto its broadest side
            let k = (0..3).min_by(|&a, &b| self.half[a].total_cmp(&self.half[b])).unwrap();
            let up = axes[k] * axes[k].y.signum();
            self.om = self.om * (1.0 - 5.0 * dt).max(0.0) + up.cross(DVec3::Y) * 26.0 * dt;
            if self.vel.length() < 0.6 && self.om.length() < 0.8 { self.still += dt; } else { self.still = 0.0; }
        }
    }
}
