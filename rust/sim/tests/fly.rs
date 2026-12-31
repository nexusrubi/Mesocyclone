use sim::{car::*, glam::DVec3, storm::*, vehicles::*};
const DT: f64 = 1.0 / 120.0;
fn farmland() -> f64 { (1..60).find(|&i| (0..5).all(|j| sim::plan::kind(i, j) < 2)).unwrap() as f64 * 800.0 }
/// A tornado passes straight over a deployed vehicle: did the spikes snap, how high did it fly, and how far.
fn pass(id: &str, kind: Kind) -> (bool, f64, f64) {
    let mut c = Car::new(by_id(id).unwrap(), farmland(), 200.0, 0.0);
    for _ in 0..240 { c.step(DT); }
    c.toggle_deploy().unwrap();
    for _ in 0..(21.0 / DT) as usize { c.step(DT); }
    let (start, mut high) = (c.pos, 0f64);
    let mut s = Storm::new(Some(kind), Some(Class::Classic), 5);
    s.mature();
    (s.x, s.z, s.dir, s.v) = (c.pos.x - 420.0, c.pos.z, std::f64::consts::FRAC_PI_2, 5.5);
    for i in 0..(150.0 / DT) as usize {
        s.step(DT);
        c.wind = s.on_vehicle(c.pos, i as f64 * DT, c.torn);
        c.step(DT);
        assert!(c.pos.is_finite());
        high = high.max(c.pos.y - start.y);
    }
    (c.torn, high, (c.pos - start).with_y(0.0).length())
}
#[test]
fn too_much_wind_snaps_the_spikes_and_it_flies() {
    for id in ["d1", "d2", "d3", "tiv2"] {
        for k in [Kind::Rope, Kind::Cone, Kind::Vee, Kind::Stove, Kind::Wedge] {
            let (torn, high, far) = pass(id, k);
            println!("{id:5} {k:?}: snapped {torn}, {high:.1} m up, {far:.0} m away");
            if !torn { assert!(far < 2.5, "{id} {k:?} holds"); } else { assert!(high > 2.0 && high < 250.0 && far > 15.0, "{id} {k:?} flies"); }
        }
    }
}
