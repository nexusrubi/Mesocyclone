//! When do a parked and locked vehicle's spikes snap as a tornado comes over? Used to time videos: when <car> <kind> <ahead> <aside> <start z>
use sim::{car::*, glam::DVec3, storm::*, vehicles::*};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<f64>().unwrap();
    let mut c = Car::new(by_id(&a[0]).unwrap(), -1.85, n(4), 0.0);
    const DT: f64 = 1.0 / 120.0;
    for _ in 0..240 { c.step(DT); }
    c.toggle_deploy().unwrap();
    for _ in 0..2640 { c.step(DT); }
    let mut s = Storm::new(KINDS.iter().find(|k| k.id == a[1]).map(|k| k.kind), Some(Class::Classic), 5);
    s.mature();
    (s.dir, s.v) = (2.6, 5.0);
    let d = DVec3::new(s.dir.sin(), 0.0, s.dir.cos());
    let at = c.pos - d * n(2) + DVec3::new(d.z, 0.0, -d.x) * n(3);
    (s.x, s.z) = (at.x, at.z);
    println!("storm starts at {:.0},{:.0}", at.x, at.z);
    let from = c.pos;
    for i in 0..(40.0 / DT) as usize {
        let t = i as f64 * DT;
        s.step(DT);
        c.wind = s.on_vehicle(c.pos, t, c.torn);
        let was = c.torn;
        c.step(DT);
        if c.torn && !was { println!("snaps at {t:.1} s, wind {:.0} mph", c.wind.with_y(0.0).length() * 2.237); }
        if i % 120 == 0 { let p = c.pos - from; println!("{t:4.0}s {:3.0} mph strain {:.2}  {:5.0} {:5.1} {:5.0}  {:?}  inside {:.2}", c.wind.with_y(0.0).length() * 2.237, c.out.strain, p.x, p.y, p.z, c.out.state, ((s.shape.rg.max(s.shape.core * 1.05) * 1.08 - (c.pos.x - s.x).hypot(c.pos.z - s.z)) / (s.shape.rg.max(s.shape.core * 1.05) * 0.3)).clamp(0.0, 1.0)); }
    }
}
