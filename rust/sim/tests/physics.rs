use sim::{car::*, glam::DVec3, vehicles::*};
const DT: f64 = 1.0 / 120.0;
/// A north-south road through open farmland, away from town curbs.
fn farmland() -> f64 { (1..60).find(|&i| (0..5).all(|j| sim::plan::kind(i, j) < 2)).unwrap() as f64 * 800.0 }
fn run(c: &mut Car, secs: f64, mut f: impl FnMut(&mut Car, f64)) {
    for i in 0..(secs / DT) as usize { f(c, i as f64 * DT); c.step(DT); }
}
fn limit(s: &'static Spec, dep: bool, dir: DVec3, x: f64) -> String {
    let mut c = Car::new(s, farmland() + x, 200.0, 0.0);
    run(&mut c, 2.0, |_, _| {});
    if dep { c.toggle_deploy().unwrap(); run(&mut c, 21.0, |_, _| {}); }
    wind_limit(&mut c, dir, DT).map_or(">320".into(), |(m, w)| format!("{m:.0} {w}"))
}
fn check(id: &str) {
    let s = by_id(id).unwrap();
    let mut c = Car::new(s, farmland(), 100.0, 0.0);
    run(&mut c, 3.0, |_, _| {});
    assert!(c.vel.length() < 0.05, "{id} settles");
    assert!((c.wheels[0].h - s.lift).abs() < 0.03, "{id} ride height {}", c.wheels[0].h);
    let mut t60 = 0.0;
    run(&mut c, 40.0, |c, t| { c.input.gas = 1.0; if t60 == 0.0 && c.speed() * MPH > 60.0 { t60 = t; } });
    let top = c.speed() * MPH;
    assert_eq!(c.toggle_deploy(), Err(Refuse::Moving));
    let z = c.pos.z;
    c.input.gas = 0.0;
    let mut stop = 0.0;
    run(&mut c, 12.0, |c, _| { c.input.brake = 1.0; if stop == 0.0 && c.speed() < 0.3 { stop = c.pos.z - z; } });
    assert!(stop > 0.0, "{id} stops");
    let mut e = Car::new(s, farmland(), 0.0, 0.0);
    run(&mut e, 25.0, |e, t| { e.input.gas = if e.speed() < 12.0 { 0.6 } else { 0.0 }; e.input.steer = if t > 6.0 { 1.0 } else { 0.0 }; });
    assert!(e.up().y > 0.9, "{id} stays upright in a turn");
    let mut d = Car::new(s, farmland(), 100.0, 0.0);
    run(&mut d, 2.0, |_, _| {});
    d.toggle_deploy().unwrap();
    run(&mut d, 21.0, |_, _| {});
    assert!(d.deployed(), "{id} deploys");
    assert_eq!(d.anchors.len(), s.spikes.len(), "{id} spikes in");
    if id != "meso" { assert!(d.out.seal > 0.8, "{id} seal {}", d.out.seal); }
    let p = d.pos;
    d.input.gas = 1.0;
    run(&mut d, 3.0, |_, _| {});
    assert!(p.distance(d.pos) < 0.05, "{id} locked");
    d.input.gas = 0.0;
    d.toggle_deploy().unwrap();
    run(&mut d, 21.0, |_, _| {});
    assert!(!d.busy(), "{id} retracts");
    println!("{id:5} 0-60 {t60:.1}s top {top:.0}mph 60+ stop {stop:.0}m | parked {}, deployed {}, nose-in {} | field {}",
        limit(s, false, DVec3::X, 0.0), limit(s, true, DVec3::X, 0.0), limit(s, true, DVec3::NEG_Z, 0.0), limit(s, true, DVec3::X, 200.0));
}
#[test] fn d1() { check("d1") }
#[test] fn d2() { check("d2") }
#[test] fn d3() { check("d3") }
#[test] fn tiv2() { check("tiv2") }
#[test] fn meso() { check("meso") }
