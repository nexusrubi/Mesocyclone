use sim::{plan::*, terrain::*};
#[test]
fn kansas() {
    let n = towns().count();
    assert_eq!(n, TOWNS.len(), "every town has its own cell");
    let at = |name: &str| towns().find(|t| t.1 == name).unwrap().0;
    assert_eq!(at("Pratt"), (0, 0));
    assert!(at("Wichita").0 < 0 && at("Dodge City").0 > 0 && at("Hays").1 > 0, "east is -x, north is +z");
    let mut used = std::collections::BTreeMap::new();
    for ((i, j), name) in towns() { let k = kind(i, j); assert!(k >= FIRST_TOWN, "{name}"); used.entry(ALL[k].name.clone()).or_insert(vec![]).push(name); }
    for (k, v) in used { println!("{k}: {v:?}"); }
}
#[test]
fn buildings_stand_clear() {
    assert_eq!(ALL.len(), PLANS);
    for (k, p) in ALL.iter().enumerate() {
        println!("plan {k} {}: {} slabs, {} buildings, {} props", p.name, p.slabs.len(), p.lots.len(), p.props.len());
        for a in &p.lots { let r = a.size.0.min(a.size.1) / 2.0; assert!(a.x.abs() - r > 4.2 && a.z.abs() - r > 4.2, "plan {k}: {:?} at {} {} is on the highway", a.what, a.x, a.z); }
        for c in p.props.iter().filter(|c| c.what == Prop::Car) {
            assert!(!(c.x.abs() < 4.6 || c.z.abs() < 4.6), "plan {k}: car parked on the highway at {} {}", c.x, c.z);
            for a in &p.lots { let (s, t) = a.turn.sin_cos(); let (x, z) = (c.x - a.x, c.z - a.z); let (u, v) = (x * t - z * s, x * s + z * t); assert!(u.abs() > a.size.0 / 2.0 || v.abs() > a.size.1 / 2.0, "plan {k}: car inside {:?} at {} {}", a.what, c.x, c.z); }
        }
    }
}
#[test]
fn towns_are_level_and_paved() {
    for (x, z) in [(20.0, 60.0), (-150.0, 60.0), (110.0, 90.0)] { assert!(height(x, z).abs() < 0.03, "{x} {z}: {}", height(x, z)); }
    assert!(bump(0.0, 3.0) > 0.2, "roundabout centre is raised");
    // no cliffs where a town meets the fields
    for k in 0..4000 { let (x, z) = (k as f64 * 0.37 + 0.2, 180.0); let d = (height(x + 0.5, z) - height(x, z)).abs(); assert!(d < 0.3, "step of {d} m at {x}"); }
}
