use sim::storm::*;
#[test]
fn two_hundred_storms() {
    let (mut kinds, mut lifted) = ([0; 5], 0);
    for seed in 0..200 {
        let mut s = Storm::new(None, None, seed);
        s.v = 12.0;
        let (mut first, mut peak, mut last) = (0.0, 0.0f64, s.phase);
        for i in 0..(500 * 30) {
            s.step(1.0 / 30.0);
            let w = s.wind(s.x + s.shape.core, s.z, s.t).length() * 2.237;
            assert!(w.is_finite() && s.form.iter().all(|f| (0.0..=1.0).contains(f)) && (0.0..=1.0).contains(&s.touch), "seed {seed}");
            if s.phase != last { assert!(s.phase == Phase::WallCloud || s.phase == Phase::Rotation || s.phase as u8 == last as u8 + 1, "seed {seed} {last:?} to {:?}", s.phase); last = s.phase; }
            if s.phase < Phase::Funnel && s.cycle == 0 && !s.lifted { assert_eq!(s.touch, 0.0); }
            if s.down() { if first == 0.0 { first = i as f64 / 30.0; kinds[s.kind as usize] += 1; } peak = peak.max(w); }
        }
        assert!(first > 35.0 && first < 160.0, "seed {seed} first tornado at {first}");
        assert!(peak > 60.0 && peak < 330.0, "seed {seed} peak {peak}");
        lifted += s.lifted as u32;
    }
    println!("first tornado kinds {kinds:?}, storms where a funnel lifted first {lifted}");
    assert!(kinds.iter().all(|&k| k > 5));
}
