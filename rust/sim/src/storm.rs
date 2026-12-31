//! The life of one storm: cumulus towers, thunderstorm, rotation, wall cloud, funnel, tornado, rope-out, then it cycles.
use crate::terrain::smooth;
use glam::DVec3;

/// Cloud base height, metres (scaled down from real life so it fits the map).
pub const BASE: f64 = 450.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Rope, Cone, Vee, Stove, Wedge }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class { Classic, LowPrecip, HighPrecip }
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
pub enum Phase { Towers, Thunderstorm, Rotation, WallCloud, Funnel, Tornado, RopeOut }

/// Funnel radius at ground and cloud, how late it flares, snaking, raggedness, debris cloud radius and height, wind in mph, core radius.
#[derive(Clone, Copy, Debug)]
pub struct Shape { pub rg: f64, pub rt: f64, pub pw: f64, pub bend: f64, pub turb: f64, pub deb: f64, pub deb_h: f64, pub wind: f64, pub core: f64 }
const fn sh(rg: f64, rt: f64, pw: f64, bend: f64, turb: f64, deb: f64, deb_h: f64, wind: f64, core: f64) -> Shape {
    Shape { rg, rt, pw, bend, turb, deb, deb_h, wind, core }
}
const BABY: Shape = sh(2.5, 26.0, 1.6, 34.0, 0.14, 30.0, 16.0, 72.0, 17.0);

pub struct KindInfo { pub kind: Kind, pub id: &'static str, pub name: &'static str, pub note: &'static str, pub ef: &'static str, pub odds: f64, pub shape: Shape }
pub static KINDS: [KindInfo; 5] = [
    KindInfo { kind: Kind::Rope, id: "rope", name: "Rope", note: "Thin and snaking. Small, but it can still be strong.", ef: "EF1", odds: 26.0, shape: sh(8.0, 22.0, 1.5, 95.0, 0.18, 36.0, 24.0, 105.0, 28.0) },
    KindInfo { kind: Kind::Cone, id: "cone", name: "Cone", note: "Wider at the cloud than at the ground.", ef: "EF2", odds: 30.0, shape: sh(46.0, 128.0, 2.1, 26.0, 0.34, 85.0, 45.0, 135.0, 66.0) },
    KindInfo { kind: Kind::Vee, id: "vee", name: "V-shape", note: "Straight sides, very wide at the cloud base.", ef: "EF3", odds: 14.0, shape: sh(30.0, 225.0, 1.25, 12.0, 0.27, 105.0, 50.0, 160.0, 72.0) },
    KindInfo { kind: Kind::Stove, id: "stove", name: "Stovepipe", note: "Nearly the same width from cloud to ground.", ef: "EF4", odds: 16.0, shape: sh(64.0, 76.0, 1.6, 16.0, 0.20, 140.0, 55.0, 180.0, 80.0) },
    KindInfo { kind: Kind::Wedge, id: "wedge", name: "Wedge", note: "Wider than it is tall. The most dangerous to approach.", ef: "EF5", odds: 14.0, shape: sh(170.0, 520.0, 0.85, 6.0, 0.3, 300.0, 80.0, 215.0, 200.0) },
];
impl Kind { pub fn info(self) -> &'static KindInfo { &KINDS[self as usize] } }
pub struct ClassInfo { pub class: Class, pub id: &'static str, pub name: &'static str, pub note: &'static str }
/// National Weather Service supercell families.
pub static CLASSES: [ClassInfo; 3] = [
    ClassInfo { class: Class::Classic, id: "classic", name: "Classic", note: "Big flat base, striped updraft, rain off to one side." },
    ClassInfo { class: Class::LowPrecip, id: "lp", name: "Low precip", note: "Skinny corkscrew tower with a flared base and almost no rain." },
    ClassInfo { class: Class::HighPrecip, id: "hp", name: "High precip", note: "Heavy rain wraps around it and can hide the tornado." },
];
impl Phase {
    pub fn name(self) -> &'static str {
        ["Cumulus towers", "Thunderstorm", "Rotation", "Wall cloud", "Funnel cloud", "Tornado", "Roping out"][self as usize]
    }
    fn next(self) -> Phase {
        use Phase::*;
        match self { Towers => Thunderstorm, Thunderstorm => Rotation, Rotation => WallCloud, WallCloud => Funnel, Funnel => Tornado, Tornado => RopeOut, RopeOut => Rotation }
    }
}
// tower, anvil, rain, rotation at the end of each phase, and how long the phase lasts (seconds)
const GOAL: [[f64; 4]; 7] = [[0.55, 0.0, 0.05, 0.0], [1.0, 0.85, 0.8, 0.0], [1.0, 1.0, 1.0, 0.5], [1.0; 4], [1.0; 4], [1.0; 4], [1.0, 1.0, 1.0, 0.55]];
const LEN: [(f64, f64); 7] = [(9.0, 15.0), (11.0, 17.0), (9.0, 22.0), (9.0, 20.0), (6.0, 14.0), (70.0, 170.0), (14.0, 24.0)];

/// Small repeatable random generator, so a storm can be replayed from its seed.
#[derive(Clone, Debug)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Rng(seed ^ 0x9E37_79B9_7F4A_7C15) }
    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn between(&mut self, (a, b): (f64, f64)) -> f64 { a + self.unit() * (b - a) }
}
fn ease(x: f64) -> f64 { smooth(0.0, 1.0, x) }
fn mix(a: f64, b: f64, k: f64) -> f64 { a + (b - a) * k }

#[derive(Clone, Debug)]
pub struct Storm {
    want: Option<Kind>,
    pub class: Class,
    pub kind: Kind,
    pub x: f64,
    pub z: f64,
    pub dir: f64,
    /// Ground speed, m/s.
    pub v: f64,
    pub t: f64,
    pub spin: f64,
    seed: f64,
    /// Tower, anvil, rain, rotation, each 0 to 1.
    pub form: [f64; 4],
    /// How far the funnel reaches down, 0 to 1.
    pub touch: f64,
    pub power: f64,
    pub size: f64,
    pub cycle: u32,
    pub shape: Shape,
    pub phase: Phase,
    pt: f64,
    len: f64,
    from: [f64; 4],
    size0: f64,
    touch0: f64,
    strength: f64,
    born: f64,
    grow: f64,
    fizzle: bool,
    pub lifted: bool,
    rng: Rng,
}
impl Storm {
    pub fn new(kind: Option<Kind>, class: Option<Class>, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let class = class.unwrap_or_else(|| match rng.unit() { r if r < 0.5 => Class::Classic, r if r < 0.75 => Class::LowPrecip, _ => Class::HighPrecip });
        let mut s = Self {
            want: kind, class, kind: Kind::Cone, x: 0.0, z: 0.0, dir: 0.0, v: 0.0, t: 0.0, spin: rng.unit() * 6.0, seed: rng.unit() * 9.0,
            form: [0.2, 0.0, 0.0, 0.0], touch: 0.0, power: 0.0, size: 0.0, cycle: 0, shape: BABY, phase: Phase::Towers, pt: 0.0, len: 1.0,
            from: [0.0; 4], size0: 0.0, touch0: 0.0, strength: 1.0, born: 0.0, grow: 1.0, fizzle: false, lifted: false, rng,
        };
        s.new_tornado();
        s.enter(Phase::Towers);
        s
    }
    fn new_tornado(&mut self) {
        self.kind = self.want.unwrap_or_else(|| {
            let mut r = self.rng.unit() * KINDS.iter().map(|k| k.odds).sum::<f64>();
            KINDS.iter().find(|k| { r -= k.odds; r < 0.0 }).unwrap_or(&KINDS[1]).kind
        });
        self.strength = self.rng.between((0.86, 1.1));
        self.born = self.rng.between((0.02, 0.4));
        self.grow = self.rng.between((14.0, 55.0));
        self.fizzle = self.rng.unit() < 0.22;
    }
    fn enter(&mut self, p: Phase) {
        self.phase = p;
        self.pt = 0.0;
        self.len = self.rng.between(LEN[p as usize]);
        (self.from, self.size0, self.touch0) = (self.form, self.size, self.touch);
    }
    /// Jumps straight to a full-grown tornado.
    pub fn mature(&mut self) {
        self.form = [1.0; 4];
        (self.born, self.size, self.touch, self.power) = (1.0, 1.0, 1.0, 1.0);
        self.enter(Phase::Tornado);
        (self.grow, self.len) = (1.0, 400.0);
        self.shape_up();
    }
    fn shape_up(&mut self) {
        let (e, t, b) = (ease(self.size), self.kind.info().shape, BABY);
        self.shape = sh(mix(b.rg, t.rg, e), mix(b.rt, t.rt, e), mix(b.pw, t.pw, e), mix(b.bend, t.bend, e), mix(b.turb, t.turb, e), mix(b.deb, t.deb, e), mix(b.deb_h, t.deb_h, e), mix(b.wind, t.wind, e) * mix(1.0, self.strength, e), mix(b.core, t.core, e));
        if self.phase == Phase::RopeOut { self.shape.bend += 85.0 * ease(self.pt / self.len); }
    }
    pub fn step(&mut self, dt: f64) {
        self.t += dt;
        self.pt += dt;
        let k = self.pt / self.len;
        for i in 0..4 { self.form[i] = mix(self.from[i], GOAL[self.phase as usize][i], ease(k)); }
        self.spin += dt * 0.013 * self.form[3];
        match self.phase {
            Phase::Funnel => { self.size = self.born; self.touch = ease(k) * 0.72; }
            Phase::Tornado => {
                self.touch = (self.touch + dt / 7.0).min(1.0);
                let w = 0.06 * (self.t * 0.21 + self.seed).sin();
                self.size = (mix(self.born, 1.0, ease(self.pt / self.grow)) + w * ease(self.pt / 20.0)).max(self.born).min(1.0);
            }
            Phase::RopeOut => { self.size = self.size0 * (1.0 - ease(k * 1.4)); self.touch = self.touch0 * (1.0 - ease((k - 0.45) / 0.55)); }
            _ => self.touch = (self.touch - dt / 5.0).max(0.0),
        }
        // the dust whirl on the ground shows up before the funnel gets there
        self.power = ease((self.touch - 0.38) / 0.45) * mix(0.55, 1.0, self.size);
        self.shape_up();
        if k >= 1.0 {
            if self.phase == Phase::Funnel && self.fizzle {
                (self.fizzle, self.lifted) = (false, true);
                self.enter(Phase::WallCloud);
            } else {
                if self.phase == Phase::RopeOut { self.cycle += 1; self.new_tornado(); }
                self.enter(self.phase.next());
            }
        }
        if self.v > 0.0 {
            self.dir += (self.t * 0.13 + self.seed).sin() * 0.010 * dt;
            self.x += self.dir.sin() * self.v * dt;
            self.z += self.dir.cos() * self.v * dt;
        }
    }
    pub fn down(&self) -> bool { self.phase >= Phase::Tornado && self.power > 0.3 }
    /// All the air a vehicle feels. One that has broken loose is also drawn in towards the core.
    pub fn on_vehicle(&self, p: DVec3, time: f64, loose: bool) -> DVec3 {
        let v = self.wind(p.x, p.z, time) + DVec3::Y * self.updraft(p.x, p.y, p.z);
        if !loose { return v; }
        let to = DVec3::new(self.x - p.x, 0.0, self.z - p.z);
        let r = to.length() / self.shape.core.max(1.0);
        v + to.normalize_or_zero() * (self.shape.wind / 2.237 * self.power * 1.5 * ((r - 0.25) / 0.5).clamp(0.0, 1.0) * (-(r - 1.0).max(0.0) * 1.2).exp())
    }
    /// Rising air inside the tornado, m/s.
    pub fn updraft(&self, x: f64, y: f64, z: f64) -> f64 {
        let r = (x - self.x).hypot(z - self.z) / self.shape.core.max(1.0);
        self.power * self.shape.wind / 2.237 * 0.42 * (-(r - 0.7).powi(2) * 1.4).exp() * (1.0 - y / 260.0).max(0.0)
    }
    /// Inflow toward the storm plus a counterclockwise vortex, strongest at the edge of the core. m/s.
    pub fn wind(&self, x: f64, z: f64, time: f64) -> DVec3 {
        let (s, dx, dz) = (&self.shape, x - self.x, z - self.z);
        let r = dx.hypot(dz).max(1.0);
        let c = s.core;
        let v = s.wind / 2.237 * if r < c { r / c } else { (c / r).powf(0.85) } * self.power;
        let f = (1500.0 / r).min(1.0);
        let gust = 1.0 + 0.10 * (time * 2.7 + x * 0.02).sin() + 0.06 * (time * 6.1).sin();
        let m = 9.0 * self.form[3] * (900.0 / r).min(1.0) * (r / 300.0).min(1.0);
        let drift = self.v * f * 0.5 * self.form[0];
        let a = v * if r < c { 0.1 } else { 0.42 } + m;
        DVec3::new((dz / r * v - dx / r * a) * gust + self.dir.sin() * drift + 2.0, 0.0, (-dx / r * v - dz / r * a) * gust + self.dir.cos() * drift)
    }
}
