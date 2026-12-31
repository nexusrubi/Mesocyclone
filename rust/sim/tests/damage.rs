use sim::{damage::{Kind::*, *}, glam::DVec3};
/// A plain house: walls round the edge, roof over it, rooms inside.
fn house(class: Class, seed: u64) -> Frame {
    let mut v = vec![(Slab, DVec3::ZERO)];
    for i in -3..=3 { for j in -2..=2 {
        let (x, z) = (i as f64 * 2.2, j as f64 * 2.2);
        v.push((Deck, DVec3::new(x, 4.0, z))); v.push((Cover, DVec3::new(x, 4.1, z)));
        if (i as i32).abs() == 3 || (j as i32).abs() == 2 { v.push((Wall, DVec3::new(x, 1.8, z))); if (i + j) % 2 == 0 { v.push((Glass, DVec3::new(x, 1.8, z))); } }
    } }
    for k in -2..=2 { v.push((Inner, DVec3::new(k as f64 * 2.0, 1.8, 0.0))); }
    Frame::new(class, seed, &v)
}
#[test]
fn damage_matches_the_ef_scale() {
    for class in [Class::Weak, Class::Typical, Class::Strong, Class::Masonry, Class::Barn] {
        println!("{}", class.name());
        let mut last = [1.0; 5];
        for (n, mph) in [(0, 75.0), (1, 98.0), (2, 123.0), (3, 150.0), (4, 183.0), (5, 210.0)] {
            let mut s = [0.0; 5];
            let mut words = vec![];
            for seed in 0..40 {
                let mut f = house(class, seed);
                for t in 0..20 * 15 { let a = seed as f64 + t as f64 * 0.004; f.step(DVec3::new(a.sin(), 0.0, a.cos()) * mph, 1.0 / 15.0); }
                for (v, k) in s.iter_mut().zip([Cover, Glass, Deck, Wall, Inner]) { *v += f.left(k) / 40.0; }
                words.push(f.verdict());
            }
            words.sort(); words.dedup();
            println!("  EF{n} {mph:3.0} mph left: shingles {:3.0}% glass {:3.0}% roof {:3.0}% walls {:3.0}% rooms {:3.0}%  {words:?}", s[0] * 100.0, s[1] * 100.0, s[2] * 100.0, s[3] * 100.0, s[4] * 100.0);
            for k in 0..5 { assert!(s[k] <= last[k] + 0.02, "stronger wind never does less"); }
            if class == Class::Typical {
                match n {
                    0 => assert!(s[0] > 0.9 && s[2] > 0.99 && s[3] > 0.99),
                    1 => assert!(s[0] < 0.6 && s[2] > 0.9 && s[3] > 0.99),
                    2 => assert!(s[2] < 0.75 && s[3] > 0.8),
                    3 => assert!(s[2] < 0.1 && s[3] < 0.6 && s[4] > 0.7),
                    4 => assert!(s[3] < 0.05 && s[4] < 0.6),
                    _ => assert!(s[3] < 0.001 && s[4] < 0.05),
                }
            }
            last = s;
        }
    }
}
#[test]
fn wreckage_flies_and_settles() {
    for (what, half, mass) in [("plywood", DVec3::new(1.1, 0.02, 1.1), 40.0), ("wall panel", DVec3::new(1.1, 1.3, 0.08), 190.0), ("car", DVec3::new(0.95, 0.75, 2.3), 1700.0)] {
        let area = 4.0 * (half.x * half.y).max(half.y * half.z).max(half.x * half.z);
        let fly = |mph: f64| {
            let mut b = Body { pos: DVec3::new(0.0, 2.0, 0.0), vel: DVec3::ZERO, q: Default::default(), om: DVec3::ZERO, half, sail: area / mass, still: 0.0, seed: 0.5, mass };
            let (mut top, mut fast) = (0f64, 0f64);
            for t in 0..60 * 20 { let w = if t < 360 { mph / 2.237 } else { 0.0 }; b.step(DVec3::new(w, 0.0, 0.0), 0.0, 1.0 / 60.0); assert!(b.pos.is_finite()); top = top.max(b.pos.y); fast = fast.max(b.vel.length()); }
            (b.pos.x, top, fast * 2.237, b.still > 0.6)
        };
        for mph in [80.0, 130.0, 200.0] { let r = fly(mph); println!("{what:10} {mph} mph for 6 s: carried {:4.0} m, up to {:3.0} m high, {:3.0} mph, at rest {}", r.0, r.1, r.2, r.3); assert!(r.3, "comes to rest"); assert!(r.2 < mph * 1.25); }
    }
}
