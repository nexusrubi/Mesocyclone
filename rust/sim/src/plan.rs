//! Kansas: real towns at their true positions relative to each other (10 km of road becomes one 800 m map cell), and the street plan of every kind of cell.
//! One plan feeds the graphics, the physics and the grass, so grass never grows through pavement and curbs can be felt.
use crate::terrain::{smooth, ROAD_GAP};
use std::{collections::HashMap, f64::consts::{FRAC_PI_2, PI}, sync::LazyLock};

/// Name, latitude, longitude, size (1 small, 2 medium, 3 large). Ten of them have their real streets and buildings (see towns.bin);
/// the others borrow the plan of a real town of about their size.
pub static TOWNS: [(&str, f64, f64, u8); 96] = [
    ("Pratt", 37.644, -98.738, 2), ("Greensburg", 37.604, -99.293, 2), ("Dodge City", 37.753, -100.017, 3), ("Garden City", 37.972, -100.873, 3), ("Liberal", 37.043, -100.921, 3), ("Great Bend", 38.364, -98.765, 3),
    ("Hutchinson", 38.061, -97.930, 3), ("Wichita", 37.687, -97.330, 3), ("Salina", 38.840, -97.611, 3), ("Hays", 38.879, -99.327, 3), ("Topeka", 39.047, -95.676, 3), ("Lawrence", 38.972, -95.235, 3),
    ("Manhattan", 39.184, -96.572, 3), ("Emporia", 38.404, -96.182, 3), ("Newton", 38.047, -97.345, 2), ("McPherson", 38.371, -97.664, 2), ("El Dorado", 37.817, -96.862, 2), ("Junction City", 39.029, -96.831, 2),
    ("Kingman", 37.646, -98.114, 2), ("Medicine Lodge", 37.281, -98.580, 1), ("Kinsley", 37.923, -99.410, 1), ("Larned", 38.181, -99.099, 1), ("St. John", 38.002, -98.760, 1), ("Stafford", 37.962, -98.600, 1),
    ("Macksville", 37.958, -98.968, 1), ("Haviland", 37.618, -99.106, 1), ("Coldwater", 37.269, -99.327, 1), ("Ashland", 37.189, -99.766, 1), ("Meade", 37.285, -100.340, 1), ("Bucklin", 37.548, -99.635, 1),
    ("Spearville", 37.848, -99.754, 1), ("Jetmore", 38.084, -99.894, 1), ("Ness City", 38.453, -99.906, 1), ("La Crosse", 38.531, -99.309, 1), ("Hoisington", 38.518, -98.778, 1), ("Ellinwood", 38.356, -98.581, 1),
    ("Lyons", 38.345, -98.202, 1), ("Sterling", 38.210, -98.207, 1), ("Anthony", 37.153, -98.031, 1), ("Harper", 37.287, -98.026, 1), ("Wellington", 37.265, -97.372, 2), ("Winfield", 37.240, -96.996, 2),
    ("Arkansas City", 37.062, -97.039, 2), ("Udall", 37.389, -97.117, 1), ("Andover", 37.714, -97.136, 2), ("Haysville", 37.564, -97.352, 1), ("Hesston", 38.138, -97.431, 1), ("Russell", 38.889, -98.859, 2),
    ("Ellsworth", 38.731, -98.228, 1), ("Lindsborg", 38.574, -97.675, 1), ("Abilene", 38.917, -97.214, 2), ("Chapman", 38.972, -97.022, 1), ("Marion", 38.348, -97.017, 1), ("Council Grove", 38.661, -96.492, 1),
    ("Herington", 38.671, -96.943, 1), ("Beloit", 39.456, -98.106, 1), ("Concordia", 39.571, -97.662, 2), ("Belleville", 39.824, -97.632, 1), ("Smith Center", 39.779, -98.785, 1), ("Phillipsburg", 39.756, -99.324, 1),
    ("Norton", 39.834, -99.892, 1), ("Oberlin", 39.818, -100.528, 1), ("Goodland", 39.351, -101.710, 2), ("Colby", 39.396, -101.052, 2), ("Oakley", 39.133, -100.855, 1), ("Hoxie", 39.353, -100.442, 1),
    ("WaKeeney", 39.025, -99.880, 1), ("Stockton", 39.438, -99.265, 1), ("Osborne", 39.439, -98.695, 1), ("Plainville", 39.235, -99.298, 1), ("Scott City", 38.483, -100.907, 1), ("Leoti", 38.480, -101.358, 1),
    ("Tribune", 38.470, -101.753, 1), ("Syracuse", 37.980, -101.750, 1), ("Lakin", 37.940, -101.255, 1), ("Ulysses", 37.581, -101.355, 1), ("Hugoton", 37.175, -101.350, 1), ("Elkhart", 37.008, -101.890, 1),
    ("Sublette", 37.481, -100.843, 1), ("Cimarron", 37.807, -100.348, 1), ("Marysville", 39.841, -96.647, 1), ("Seneca", 39.834, -96.064, 1), ("Hiawatha", 39.852, -95.536, 1), ("Atchison", 39.563, -95.122, 2),
    ("Leavenworth", 39.311, -94.922, 2), ("Ottawa", 38.616, -95.268, 2), ("Iola", 37.925, -95.400, 1), ("Chanute", 37.679, -95.457, 2), ("Parsons", 37.340, -95.261, 2), ("Pittsburg", 37.411, -94.705, 2),
    ("Fort Scott", 37.840, -94.708, 1), ("Independence", 37.224, -95.708, 2), ("Coffeyville", 37.037, -95.616, 1), ("Eureka", 37.824, -96.289, 1), ("Burlington", 38.194, -95.743, 1), ("Osage City", 38.634, -95.826, 1),
];
fn cell_of(lat: f64, lon: f64) -> (i32, i32) { ((-(lon + 98.738) * 8.8).round() as i32, ((lat - 37.644) * 11.1).round() as i32) }
static MAP: LazyLock<HashMap<(i32, i32), usize>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (n, t) in TOWNS.iter().enumerate() {
        let (i, j) = cell_of(t.1, t.2);
        // two towns closer than a cell: the second moves next door
        let at = [(i, j), (i + 1, j), (i, j + 1), (i - 1, j), (i, j - 1)].into_iter().find(|c| !m.contains_key(c));
        if let Some(c) = at { m.insert(c, n); }
    }
    m
});
/// The town in a map cell, as its number in TOWNS.
pub fn town(i: i32, j: i32) -> Option<usize> { MAP.get(&(i, j)).copied() }
pub fn towns() -> impl Iterator<Item = ((i32, i32), &'static str)> { MAP.iter().map(|(c, &n)| (*c, TOWNS[n].0)) }

/// Repeatable random number, 0 to 1.
pub fn rnd(a: f64, b: f64, c: f64) -> f64 { let v = (a * 127.1 + b * 311.7 + c * 74.7).sin() * 43758.5453; v - v.floor() }

/// Farmland (0-1), a few houses and a gas station (2), roundabout in the country (3), then the real towns.
pub const FIRST_TOWN: usize = 4;
pub const PLANS: usize = FIRST_TOWN + 10;
const SMALL: [&str; 5] = ["Kingman", "Larned", "Lyons", "Medicine Lodge", "Greensburg"];
const MEDIUM: [&str; 4] = ["Pratt", "Abilene", "McPherson", "Larned"];
const LARGE: [&str; 3] = ["Hays", "Great Bend", "McPherson"];
/// Which street plan a cell uses.
pub fn kind(i: i32, j: i32) -> usize {
    if let Some(n) = town(i, j) {
        let find = |name: &str| ALL.iter().position(|p| p.name == name);
        if let Some(k) = find(TOWNS[n].0) { return k; }
        let list: &[&str] = match TOWNS[n].3 { 1 => &SMALL, 2 => &MEDIUM, _ => &LARGE };
        return find(list[(rnd(i as f64, j as f64, 5.0) * list.len() as f64) as usize]).unwrap_or(FIRST_TOWN);
    }
    match rnd(i as f64, j as f64, 77.0) { r if r < 0.14 => 2, r if r < 0.24 => 3, r if r < 0.62 => 0, _ => 1 }
}
pub fn cell(x: f64, z: f64) -> (i32, i32) { ((x / ROAD_GAP).round() as i32, (z / ROAD_GAP).round() as i32) }

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mat { Asphalt, Lot, Concrete, Curb, White, Yellow, Rail, Gravel }
#[derive(Clone, Copy, Debug)]
pub struct Rect { pub x0: f64, pub z0: f64, pub x1: f64, pub z1: f64 }
pub fn rect(x0: f64, z0: f64, x1: f64, z1: f64) -> Rect { Rect { x0: x0.min(x1), z0: z0.min(z1), x1: x0.max(x1), z1: z0.max(z1) } }
#[derive(Clone, Debug)]
pub enum Shape {
    /// Triangles, and outline segments for the sides.
    Tris(Vec<[f32; 6]>, Vec<[f32; 4]>),
    Box(Rect),
    /// Band inside a rectangle with rounded corners: corner radius, then how far in it starts and ends.
    Band(Rect, f64, f64, f64),
    /// Ring: centre, inner and outer radius.
    Ring(f64, f64, f64, f64),
}
/// A piece of pavement, `y` metres above the ground.
#[derive(Clone, Debug)]
pub struct Slab { pub shape: Shape, pub y: f64, pub mat: Mat }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lot { House, Garage, Shop, Big, Gas, Barn, Farmhouse }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prop { Tree, Car, Lamp, Pole, Stop, Yield, Signal, WaterTower, Elevator, TownSign, Hydrant }
#[derive(Clone, Copy, Debug)]
pub struct Spot<T> { pub what: T, pub x: f64, pub z: f64, pub turn: f64, /** Width and depth. */ pub size: (f64, f64) }

/// Pixels per side of a plan's map. Channels: no grass, mown lawn, gravel, levelled ground.
pub const N: usize = 1024;
pub struct Plan { pub name: String, pub slabs: Vec<Slab>, pub lots: Vec<Spot<Lot>>, pub props: Vec<Spot<Prop>>, pub mask: Vec<[u8; 4]>, raise: Vec<u8> }
pub static ALL: LazyLock<Vec<Plan>> = LazyLock::new(|| (0..FIRST_TOWN).map(make).chain(real()).collect());

const STREET: f64 = 4.0;
impl Plan {
    fn paint(&mut self, r: Rect, f: impl Fn(f64, f64, &mut [u8; 4], &mut u8)) {
        let px = |v: f64| ((v / ROAD_GAP + 0.5) * N as f64).clamp(0.0, N as f64) as usize;
        for j in px(r.z0)..(px(r.z1) + 1).min(N) { for i in px(r.x0)..(px(r.x1) + 1).min(N) {
            let at = |k: usize| ((k as f64 + 0.5) / N as f64 - 0.5) * ROAD_GAP;
            f(at(i), at(j), &mut self.mask[j * N + i], &mut self.raise[j * N + i]);
        } }
    }
    /// Levels the ground in a rectangle, easing back into the hills around it.
    fn level(&mut self, r: Rect, ease: f64) {
        self.paint(rect(r.x0 - ease, r.z0 - ease, r.x1 + ease, r.z1 + ease), |x, z, m, _| {
            let out = (r.x0 - x).max(x - r.x1).max(0.0).hypot((r.z0 - z).max(z - r.z1).max(0.0));
            m[3] = m[3].max(((1.0 - smooth(0.0, ease, out)) * 255.0) as u8);
        });
    }
    fn slab(&mut self, shape: Shape, y: f64, mat: Mat) {
        if matches!(mat, Mat::White | Mat::Yellow | Mat::Rail) { self.slabs.push(Slab { shape, y, mat }); return; }
        if let Shape::Tris(tris, _) = &shape {
            let top = (y * 400.0) as u8;
            for t in tris {
                let p = [0, 2, 4].map(|k| (t[k] as f64, t[k + 1] as f64));
                let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
                if area.abs() < 1e-6 { continue; }
                let (x0, x1) = p.iter().fold((1e9f64, -1e9f64), |r, v| (r.0.min(v.0), r.1.max(v.0)));
                let (z0, z1) = p.iter().fold((1e9f64, -1e9f64), |r, v| (r.0.min(v.1), r.1.max(v.1)));
                self.paint(rect(x0 - 0.4, z0 - 0.4, x1 + 0.4, z1 + 0.4), |x, z, m, up| {
                    let d = (0..3).map(|k| { let (a, b) = (p[k], p[(k + 1) % 3]); ((b.0 - a.0) * (z - a.1) - (b.1 - a.1) * (x - a.0)) * area.signum() / (b.0 - a.0).hypot(b.1 - a.1).max(1e-6) }).fold(1e9, f64::min);
                    if d > -0.4 { m[0] = 255; if mat == Mat::Gravel { m[2] = 255; } }
                    if d > 0.0 { *up = (*up).max(top); }
                });
            }
            self.slabs.push(Slab { shape, y, mat });
            return;
        }
        let (r, grow) = (match shape { Shape::Box(r) | Shape::Band(r, ..) => r, Shape::Ring(x, z, _, b) => rect(x - b, z - b, x + b, z + b), Shape::Tris(..) => unreachable!() }, 0.45);
        let top = (y * 400.0) as u8;
        self.paint(rect(r.x0 - grow, r.z0 - grow, r.x1 + grow, r.z1 + grow), |x, z, m, up| {
            let inside = match shape {
                Shape::Box(_) => (r.x0 - x).max(x - r.x1).max(r.z0 - z).max(z - r.z1),
                Shape::Band(_, c, a, b) => { let d = round_dist(r, c, x, z); (a - d).max(d - b) }
                Shape::Tris(..) => unreachable!(),
                Shape::Ring(cx, cz, a, b) => { let d = (x - cx).hypot(z - cz); (a - d).max(d - b) }
            };
            if inside < grow { m[0] = 255; }
            if inside < 0.0 { *up = (*up).max(top); }
        });
        self.slabs.push(Slab { shape, y, mat });
    }
    fn lot(&mut self, what: Lot, x: f64, z: f64, turn: f64, size: (f64, f64)) { self.lots.push(Spot { what, x, z, turn, size }); }
    fn prop(&mut self, what: Prop, x: f64, z: f64, turn: f64) { self.props.push(Spot { what, x, z, turn, size: (0.0, 0.0) }); }
    /// House with driveway, front walk and foundation. (x, z) is on the centre line of its street, `turn` faces the street.
    fn house(&mut self, x: f64, z: f64, turn: f64, seed: f64) {
        let (s, c) = (turn.sin().round(), turn.cos().round());
        // local to town: b metres back from the street, a metres to the side
        let to = |a: f64, b: f64| (x + a * c - b * s, z - a * s - b * c);
        let bx = |a0: f64, b0: f64, a1: f64, b1: f64| { let (p, q) = (to(a0, b0), to(a1, b1)); Shape::Box(rect(p.0, p.1, q.0, q.1)) };
        let (hx, hz) = to(0.0, 25.0);
        self.lot(Lot::House, hx, hz, turn, (12.0 + 3.0 * rnd(seed, 7.0, 0.0), 9.0 + 2.0 * rnd(seed, 8.0, 0.0)));
        self.slab(bx(8.2, STREET, 11.4, 27.0), 0.15, Mat::Concrete);
        self.slab(bx(-0.6, 5.5, 0.6, 18.5), 0.14, Mat::Concrete);
        if rnd(seed, 1.0, 0.0) > 0.3 { let (cx, cz) = to(9.8, 21.4); self.prop(Prop::Car, cx, cz, turn + if rnd(seed, 2.0, 0.0) > 0.5 { 0.0 } else { PI }); }
        for (k, a, b) in [(3.0, -8.5, 11.5), (4.0, -7.0, 41.0), (5.0, 6.0, 46.0)] { if rnd(seed, k, 0.0) > 0.35 { let (tx, tz) = to(a + rnd(seed, k, 1.0) * 2.0, b + rnd(seed, k, 2.0) * 4.0); self.prop(Prop::Tree, tx, tz, rnd(seed, k, 3.0) * 6.0); } }
    }
    fn stripes(&mut self, x: f64, z: f64, across_x: bool, half: f64) {
        let mut a = -half + 0.5;
        while a < half - 0.3 {
            self.slab(Shape::Box(if across_x { rect(x + a, z - 1.5, x + a + 0.55, z + 1.5) } else { rect(x - 1.5, z + a, x + 1.5, z + a + 0.55) }), 0.055, Mat::White);
            a += 1.15;
        }
    }
    /// Modern single-lane roundabout: raised centre with a truck apron, splitter islands, yield lines and crosswalks.
    fn roundabout(&mut self) {
        self.level(rect(-44.0, -44.0, 44.0, 44.0), 30.0);
        self.slab(Shape::Ring(0.0, 0.0, 0.0, 19.0), 0.035, Mat::Asphalt);
        self.slab(Shape::Ring(0.0, 0.0, 8.0, 10.6), 0.10, Mat::Concrete);
        self.slab(Shape::Ring(0.0, 0.0, 7.6, 8.0), 0.32, Mat::Curb);
        self.paint(rect(-8.0, -8.0, 8.0, 8.0), |x, z, m, up| if x.hypot(z) < 7.7 { m[0] = 0; m[1] = 255; *up = 110; });
        self.slab(Shape::Ring(0.0, 0.0, 10.75, 10.9), 0.05, Mat::Yellow);
        self.prop(Prop::Tree, 0.0, 0.0, 1.0);
        for k in 0..4 {
            let (s, c) = ((k as f64 * FRAC_PI_2).sin().round(), (k as f64 * FRAC_PI_2).cos().round());
            let to = |a: f64, b: f64| (a * c + b * s, -a * s + b * c);
            let bx = |a0: f64, b0: f64, a1: f64, b1: f64| { let (p, q) = (to(a0, b0), to(a1, b1)); rect(p.0, p.1, q.0, q.1) };
            // the road widens as it meets the circle
            for (b, w) in [(15.0, 8.6), (20.0, 7.4), (25.0, 6.4), (30.0, 5.6), (35.0, 4.9)] { self.slab(Shape::Box(bx(-w, b, w, b + 5.0)), 0.03, Mat::Asphalt); }
            self.slab(Shape::Band(bx(-1.3, 20.5, 1.3, 23.4), 1.2, 0.0, 1.3), 0.15, Mat::Curb);
            self.slab(Shape::Band(bx(-1.0, 27.0, 1.0, 39.0), 0.95, 0.0, 1.0), 0.15, Mat::Curb);
            let (x, z) = to(0.0, 25.2);
            self.stripes(x, z, k % 2 == 0, 6.2);
            // broken yield line where cars enter
            for q in 0..7 { let a = 1.8 + q as f64 * 0.9; self.slab(Shape::Box(bx(a, 19.2, a + 0.5, 19.7)), 0.05, Mat::White); }
            let (x, z) = to(8.6, 21.5);
            self.prop(Prop::Yield, x, z, k as f64 * FRAC_PI_2);
            let (x, z) = to(15.4, 15.4);
            self.prop(Prop::Lamp, x, z, k as f64 * FRAC_PI_2 + PI * 1.25);
        }
    }
    /// Stop lines, crosswalks and signs or signals where two streets meet. `half` is half the width of each street.
    fn crossing(&mut self, x: f64, z: f64, half: (f64, f64), what: Prop, walk: bool) {
        for k in 0..4 {
            let (s, c) = ((k as f64 * FRAC_PI_2).sin().round(), (k as f64 * FRAC_PI_2).cos().round());
            let (w, l) = if k % 2 == 0 { half } else { (half.1, half.0) };
            let to = |a: f64, b: f64| (x + a * c + b * s, z - a * s + b * c);
            let bx = |a0: f64, b0: f64, a1: f64, b1: f64| { let (p, q) = (to(a0, b0), to(a1, b1)); rect(p.0, p.1, q.0, q.1) };
            if walk { let (px, pz) = to(0.0, l + 2.9); self.stripes(px, pz, k % 2 == 0, w); }
            self.slab(Shape::Box(bx(0.4, l + 5.2, w - 0.4, l + 5.7)), 0.055, Mat::White);
            let (px, pz) = if what == Prop::Signal { to(w + 1.2, -l - 1.2) } else { to(w + 1.2, l + 5.6) };
            self.prop(what, px, pz, k as f64 * FRAC_PI_2);
        }
    }
    fn farm(&mut self, x: f64, z: f64, south: bool) {
        // yard and lane down to the road at the nearer edge
        let road = if south { ROAD_GAP / 2.0 } else { 0.0 };
        self.level(rect(x - 46.0, z - 22.0, x + 42.0, z + 22.0), 34.0);
        let (a, b) = (z.min(road), z.max(road));
        for r in [rect(x - 11.0, a, x - 6.6, b), rect(x - 20.0, z - 16.0, x + 20.0, z + 18.0)] { self.paint(r, |_, _, m, _| { m[0] = 255; m[2] = 255; }); }
        self.paint(rect(x - 48.0, z - 24.0, x + 44.0, z + 24.0), |_, _, m, _| m[1] = 255);
        let turn = if south { 0.0 } else { PI };
        self.lot(Lot::Barn, x, z, turn, (11.0, 17.0));
        self.lot(Lot::Farmhouse, x + 30.0, z, turn, (13.0, 9.5));
        self.prop(Prop::Car, x - 13.0, z + 6.0, 0.3);
        for (a, b) in [(-30.0, 8.0), (-36.0, -9.0), (44.0, 10.0), (18.0, -20.0)] { self.prop(Prop::Tree, x + a, z + b, a); }
    }
}
/// How far inside a rounded rectangle a point lies (negative outside).
fn round_dist(r: Rect, c: f64, x: f64, z: f64) -> f64 {
    let (hx, hz) = ((r.x1 - r.x0) / 2.0, (r.z1 - r.z0) / 2.0);
    let (qx, qz) = ((x - (r.x0 + r.x1) / 2.0).abs() - hx + c, (z - (r.z0 + r.z1) / 2.0).abs() - hz + c);
    c - (qx.max(0.0).hypot(qz.max(0.0)) + qx.max(qz).min(0.0))
}
fn make(k: usize) -> Plan {
    let mut p = Plan { slabs: vec![], lots: vec![], props: vec![], mask: vec![[0; 4]; N * N], raise: vec![0; N * N], name: String::new() };
    let kf = k as f64;
    match k {
        0 => { p.farm(210.0, 74.0, false); p.farm(-190.0, -330.0, true); }
        1 => { p.farm(-230.0, 70.0, false); }
        3 => { p.roundabout(); p.farm(250.0, 78.0, false); }
        2 => {
            p.level(rect(-150.0, -60.0, 130.0, 60.0), 50.0);
            p.crossing(0.0, 0.0, (4.2, 4.2), Prop::Stop, false);
            p.lot(Lot::Gas, -36.0, 40.0, PI, (16.0, 10.0));
            p.slab(Shape::Box(rect(-62.0, 4.2, -9.0, 62.0)), 0.05, Mat::Lot);
            for q in 0..4 { p.paint(rect(24.0 + q as f64 * 26.0, -46.0, 50.0 + q as f64 * 26.0, -5.5), |_, _, m, _| m[1] = 255); p.house(37.0 + q as f64 * 26.0, 0.0, 0.0, q as f64 + 60.0); }
        }
        _ => {}
    }
    {
        for n in 0..46 {
            let (x, z) = ((rnd(n as f64, kf, 1.0) - 0.5) * 770.0, (rnd(n as f64, kf, 2.0) - 0.5) * 770.0);
            let i = ((x / ROAD_GAP + 0.5) * N as f64) as usize + ((z / ROAD_GAP + 0.5) * N as f64) as usize * N;
            if x.abs() > 16.0 && z.abs() > 16.0 && p.mask[i][0] == 0 && p.mask[i][1] == 0 { p.prop(Prop::Tree, x, z, n as f64); }
        }
    }
    p
}
/// Real street plans, cut from Overture Maps data (OpenStreetMap contributors, ODbL). Distances are in steps of 2 cm.
fn real() -> Vec<Plan> {
    let data = include_bytes!("towns.bin");
    let mut at = 0;
    let mut take = |n: usize| { at += n; &data[at - n..at] };
    macro_rules! num { ($t:ty) => { <$t>::from_le_bytes(take(size_of::<$t>()).try_into().unwrap()) }; }
    macro_rules! cm { () => { num!(i16) as f32 * 0.02 }; }
    let n = num!(u16);
    (0..n).map(|_| {
        let name = String::from_utf8_lossy(take(16)).trim_end_matches('\0').to_string();
        let mut p = Plan { slabs: vec![], lots: vec![], props: vec![], mask: vec![[0, 255, 0, 255]; N * N], raise: vec![0; N * N], name };
        // the town is level; the land eases back into the hills just past it
        p.paint(rect(-400.0, -400.0, 400.0, 400.0), |x, z, m, _| { let out = x.abs().max(z.abs()); m[3] = ((1.0 - smooth(374.0, 399.0, out)) * 255.0) as u8; if out > 376.0 { m[1] = 0; } });
        let round = num!(u8) == 1;
        let (slabs, lots, props) = (num!(u16), num!(u16), num!(u16));
        for _ in 0..slabs {
            let y = num!(f32) as f64;
            let mat = [Mat::Asphalt, Mat::Lot, Mat::Concrete, Mat::Curb, Mat::White, Mat::Yellow, Mat::Rail, Mat::Gravel][num!(u8) as usize];
            let (tris, edges) = (num!(u32), num!(u32));
            let tris = (0..tris).map(|_| [0; 6].map(|_| cm!())).collect();
            let edges = (0..edges).map(|_| [0; 4].map(|_| cm!())).collect();
            p.slab(Shape::Tris(tris, edges), y, mat);
        }
        for _ in 0..lots {
            let what = [Lot::House, Lot::Garage, Lot::Shop, Lot::Big][num!(u8) as usize];
            let (x, z) = (cm!() as f64, cm!() as f64);
            let (turn, w, d) = (num!(f32) as f64, num!(f32) as f64, num!(f32) as f64);
            p.lot(what, x, z, turn, (w, d));
        }
        for _ in 0..props {
            let what = [Prop::Tree, Prop::Car, Prop::Lamp, Prop::Pole, Prop::Stop, Prop::Yield, Prop::Signal, Prop::WaterTower, Prop::Elevator, Prop::TownSign, Prop::Hydrant][num!(u8) as usize];
            let (x, z) = (cm!() as f64, cm!() as f64);
            let turn = num!(f32) as f64;
            p.prop(what, x, z, turn);
        }
        if round { p.roundabout(); }
        p
    }).collect()
}
fn spot(x: f64, z: f64) -> (usize, f64, f64) {
    let (i, j) = cell(x, z);
    (kind_fast(i, j), (x / ROAD_GAP - i as f64 + 0.5) * N as f64 - 0.5, (z / ROAD_GAP - j as f64 + 0.5) * N as f64 - 0.5)
}
/// Cells on the map that shaders can look up; everything outside is farmland.
pub const MAP_W: i32 = 128;
pub static KINDS: LazyLock<Vec<u8>> = LazyLock::new(|| (0..MAP_W * MAP_W).map(|n| kind(n % MAP_W - MAP_W / 2, n / MAP_W - MAP_W / 2) as u8).collect());
pub fn kind_fast(i: i32, j: i32) -> usize {
    let (a, b) = (i + MAP_W / 2, j + MAP_W / 2);
    if a < 0 || b < 0 || a >= MAP_W || b >= MAP_W { 0 } else { KINDS[(b * MAP_W + a) as usize] as usize }
}
/// How level the ground is made here, 0 (hills) to 1 (flat).
pub fn flat(x: f64, z: f64) -> f64 {
    let (k, u, v) = spot(x, z);
    let (i, j) = (u.floor(), v.floor());
    let at = |a: f64, b: f64| ALL[k].mask[(b.clamp(0.0, N as f64 - 1.0) as usize) * N + a.clamp(0.0, N as f64 - 1.0) as usize][3] as f64 / 255.0;
    let (fu, fv) = (u - i, v - j);
    (at(i, j) * (1.0 - fu) + at(i + 1.0, j) * fu) * (1.0 - fv) + (at(i, j + 1.0) * (1.0 - fu) + at(i + 1.0, j + 1.0) * fu) * fv
}
/// Pavement here: is it hard, and how high it stands above the ground.
pub fn pave(x: f64, z: f64) -> (bool, f64) {
    let (k, u, v) = spot(x, z);
    let n = v.round().clamp(0.0, N as f64 - 1.0) as usize * N + u.round().clamp(0.0, N as f64 - 1.0) as usize;
    (ALL[k].mask[n][0] > 127 && ALL[k].mask[n][2] == 0, ALL[k].raise[n] as f64 / 400.0)
}
