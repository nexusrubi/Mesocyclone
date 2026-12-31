//! Ground shape and surface type. Shared by the physics and the graphics.
use glam::DVec3;

pub const ROAD_GAP: f64 = 800.0;
pub const ROAD_HALF: f64 = 4.2;

pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let x = ((x - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn to_line(v: f64) -> f64 {
    (v - (v / ROAD_GAP).round() * ROAD_GAP).abs()
}
/// Distance to the nearest road centre line.
pub fn road_dist(x: f64, z: f64) -> f64 {
    to_line(x).min(to_line(z))
}
pub fn on_road(x: f64, z: f64) -> bool {
    road_dist(x, z) < ROAD_HALF || crate::plan::pave(x, z).0
}
pub fn height(x: f64, z: f64) -> f64 {
    let hills = 3.2 * (x * 0.0113 + 1.0).sin() * (z * 0.0097).cos()
        + 1.8 * (x * 0.021 - z * 0.017).sin()
        + 0.35 * (z * 0.06 + x * 0.043).sin();
    hills * smooth(7.0, 110.0, road_dist(x, z)) * (1.0 - crate::plan::flat(x, z))
}
/// Small ruts and clods off the pavement, curbs and slabs on it; the suspension feels these.
pub fn bump(x: f64, z: f64) -> f64 {
    let (hard, up) = crate::plan::pave(x, z);
    let k = smooth(4.6, 7.5, road_dist(x, z));
    if hard || up > 0.0 || k == 0.0 {
        return up;
    }
    k * (0.032 * (x * 1.9 + z * 0.7).sin() * (z * 2.3 - x * 0.4).sin()
        + 0.018 * (x * 4.1 - z).sin() * (z * 3.7).sin())
}
pub fn normal(x: f64, z: f64) -> DVec3 {
    let e = 0.5;
    DVec3::new(height(x - e, z) - height(x + e, z), 2.0 * e, height(x, z - e) - height(x, z + e)).normalize()
}
