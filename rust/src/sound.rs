//! Everything you hear. Loops follow the engine, the road, the weather and the tornado; one-shots come from things that happen.
//! While filming, the same levels are written to a list next to the video, so its soundtrack matches the game exactly.
use crate::{cars::Drive, shot::Shot, sky::Sky, storm::Weather};
use bevy::{audio::{PlaybackSettings, Volume}, platform::collections::HashMap, prelude::*};
use std::io::Write;

/// Something that makes a sound: a family of recordings, where, and how loud up close.
#[derive(Message, Clone, Copy)]
pub struct Noise { pub what: What, pub at: Option<Vec3>, pub loud: f32 }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum What { Break, Metal, Glass, Board, Branch, Air, AirUp, Spike, Slam, Skid, Alarm, Thunder }
impl What {
    /// File names, how many takes, and the shortest gap between two of them in seconds.
    fn takes(self) -> (&'static str, u32, f32) {
        match self {
            What::Break => ("break", 4, 0.45), What::Metal => ("metal", 3, 0.25), What::Glass => ("glass", 3, 0.3), What::Board => ("board", 3, 0.15), What::Branch => ("branch", 1, 0.5), What::Air => ("air", 1, 0.5),
            What::AirUp => ("airup", 1, 0.5), What::Spike => ("spike", 1, 0.1), What::Slam => ("slam", 1, 0.3), What::Skid => ("skid", 1, 1.2), What::Alarm => ("alarm", 1, 6.0), What::Thunder => ("thunder", 4, 0.6),
        }
    }
}
const LOOPS: [&str; 13] = ["idle", "drive", "load", "tires", "gravel", "wind", "gale", "roar", "rumble", "rain", "crickets", "siren", "pump"];
#[derive(Component)]
struct Loop(usize);
#[derive(Resource)]
struct Desk { now: f32, level: [f32; 13], pitch: [f32; 13], last: HashMap<What, f32>, turn: u32, late: Vec<(f32, What, f32, f32)>, strikes: u32, log: Option<std::fs::File>, rows: u32, was: Was, files: HashMap<String, Handle<AudioSource>> }
#[derive(Default, Clone)]
struct Was { stage: Vec<f64>, torn: bool, vel: Vec3 }

pub fn plugin(app: &mut App) { app.add_message::<Noise>().add_systems(Startup, setup).add_systems(PostUpdate, (events, levels, play).chain().run_if(resource_exists::<Weather>)); }
fn setup(mut commands: Commands, server: Res<AssetServer>, shot: Res<Shot>) {
    let log = if shot.video() { shot.path.as_ref().and_then(|p| std::fs::File::create(format!("{p}.tsv")).ok()) } else { None };
    let mut files = HashMap::default();
    if shot.path.is_none() {
        for (i, n) in LOOPS.iter().enumerate() { commands.spawn((Loop(i), AudioPlayer::new(server.load(format!("sounds/{n}.ogg"))), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)))); }
        for w in [What::Break, What::Metal, What::Glass, What::Board, What::Branch, What::Air, What::AirUp, What::Spike, What::Slam, What::Skid, What::Alarm, What::Thunder] {
            let (n, k, _) = w.takes();
            for i in 1..=k { let f = file(n, k, i); files.insert(f.clone(), server.load(format!("sounds/{f}.ogg"))); }
        }
    }
    commands.insert_resource(Desk { now: 0.0, level: [0.0; 13], pitch: [1.0; 13], last: default(), turn: 0, late: vec![], strikes: 0, log, rows: 0, was: Was::default(), files });
}
fn file(n: &str, takes: u32, i: u32) -> String { if takes == 1 { n.into() } else { format!("{n}{i}") } }
/// What the vehicle did since the last frame.
fn events(mut desk: ResMut<Desk>, cars: Query<&Drive>, mut out: MessageWriter<Noise>) {
    let Ok(d) = cars.single() else { return };
    let (c, was) = (&d.car, std::mem::take(&mut desk.was));
    let mut say = |what, loud| { out.write(Noise { what, at: None, loud }); };
    if was.stage.len() == c.stage.len() {
        for (i, s) in c.spec.stages.iter().enumerate() {
            let (a, b, spikes) = (was.stage[i], c.stage[i], matches!(s.part, sim::vehicles::Part::Spikes(_)));
            if a == 0.0 && b > 0.0 && i == 0 { say(What::Air, 0.9); }
            if a < 1.0 && b >= 1.0 { if spikes { say(What::Spike, 1.0); } else { say(What::Slam, 0.55); } }
            if a >= 1.0 && b < 1.0 { say(if i == 0 { What::AirUp } else { What::Spike }, 0.6); }
        }
        // the spikes snap: steel giving way, then the body wrenching loose
        if c.torn && !was.torn { say(What::Metal, 2.4); say(What::Slam, 1.2); let now = desk.now; desk.late.extend([(now + 0.35, What::Metal, 1.9, 1.0), (now + 0.9, What::Metal, 1.4, 1.0)]); }
        let hit = c.vel.as_vec3().distance(was.vel);
        if hit > 2.6 { say(What::Slam, (hit * 0.16).min(1.4)); if hit > 4.5 { say(What::Metal, (hit * 0.11).min(1.4)); } }
        if c.speed().abs() > 6.0 && c.brk > 0.9 && c.wheels.iter().any(|w| w.slip > 1.0) { say(What::Skid, 0.6); }
    }
    desk.was = Was { stage: c.stage.clone(), torn: c.torn, vel: c.vel.as_vec3() };
}
fn levels(time: Res<Time>, w: Res<Weather>, sky: Res<Sky>, cars: Query<&Drive>, cam: Single<&Transform, With<Camera3d>>, mut desk: ResMut<Desk>) {
    let dt = time.delta_secs();
    desk.now += dt;
    let (s, ear) = (&w.storm, cam.translation);
    let far = (Vec2::new(s.x as f32, s.z as f32) - ear.xz()).length();
    let core = s.shape.core as f32;
    // loudness of the tornado: overwhelming inside, a low rumble from miles away
    let near = (core * 1.6 / (far - core * 0.6).max(core * 0.5)).clamp(0.0, 1.5) * s.power as f32 * (s.shape.wind as f32 / 150.0).clamp(0.6, 1.3);
    let blow = (s.wind(ear.x as f64, ear.z as f64, desk.now as f64).length() * 2.237) as f32;
    let mut v = [0.0f32; 13];
    let mut p = [1.0f32; 13];
    if let Ok(d) = cars.single() {
        let c = &d.car;
        let away = 1.0 / (1.0 + (c.pos.as_vec3().distance(ear) / 14.0).powi(2));
        let (rpm, gas, go) = (c.out.rpm as f32, c.gas.abs() as f32, c.speed().abs() as f32);
        let run = ((rpm - 800.0) / 1100.0).clamp(0.0, 1.0);
        (v[0], p[0]) = ((1.0 - run) * 0.55 * away, (rpm / 800.0).clamp(0.8, 1.7));
        (v[1], p[1]) = (run * (0.55 - 0.25 * gas) * away, (rpm / 2100.0).clamp(0.6, 1.9));
        (v[2], p[2]) = (run * gas * 0.75 * away, (rpm / 2500.0).clamp(0.6, 1.7));
        let on = !c.out.air as u8 as f32;
        let hard = sim::plan::pave(c.pos.x, c.pos.z).0 as u8 as f32;
        (v[3], p[3]) = ((go / 26.0).min(1.0) * 0.5 * hard * on * away, 0.7 + go / 50.0);
        (v[4], p[4]) = ((go / 14.0).min(1.0) * 0.6 * (1.0 - hard) * on * away, 0.75 + go / 45.0);
        v[12] = if c.running().is_some() { 0.6 * away } else { 0.0 };
    }
    let gale = ((blow - 45.0) / 90.0).clamp(0.0, 1.2);
    (v[5], p[5]) = ((blow / 55.0).clamp(0.08, 0.7) * (1.0 - gale * 0.6), 0.85 + blow / 260.0);
    (v[6], p[6]) = (gale, 0.8 + blow / 420.0);
    v[7] = near.powf(1.3).min(1.25);
    v[8] = (near * 1.5).min(1.0) * 0.9;
    let wet = Vec2::new(ear.x - s.x as f32 - 1450.0, ear.z - s.z as f32 + 1250.0).length();
    v[9] = (1.0 - (wet - 700.0) / 900.0).clamp(0.0, 1.0) * s.form[2] as f32 * 0.7;
    v[10] = ((sky.night - 0.3) * 1.6).clamp(0.0, 1.0) * (1.0 - blow / 45.0).clamp(0.0, 1.0) * 0.35;
    v[11] = if s.touch > 0.4 && far < 5000.0 { 0.32 * (1.0 - near * 0.5).max(0.12) } else { 0.0 };
    // no sudden jumps
    let ease = if desk.now <= dt { 1.0 } else { 1.0 - (-dt * 7.0).exp() };
    for i in 0..13 { let (a, b) = (desk.level[i], desk.pitch[i]); desk.level[i] = a + (v[i] - a) * ease; desk.pitch[i] = b + (p[i] - b) * ease; }
    if sky.strikes != desk.strikes {
        desk.strikes = sky.strikes;
        // sound needs about three seconds for each kilometre
        let d = sky.bolt_far;
        let at = desk.now + d / 343.0;
        desk.late.push((at, What::Thunder, (900.0 / (d + 300.0)).clamp(0.18, 1.2), if d < 1200.0 { 1.0 } else { 0.85 }));
    }
}
fn play(mut commands: Commands, mut desk: ResMut<Desk>, shot: Res<Shot>, mut heard: MessageReader<Noise>, cam: Single<&Transform, With<Camera3d>>, mut sinks: Query<(&Loop, &mut AudioSink)>) {
    let now = desk.now;
    let mut due: Vec<(What, f32, f32)> = vec![];
    desk.late.retain(|l| if l.0 <= now { due.push((l.1, l.2, l.3)); false } else { true });
    for n in heard.read() {
        let d = n.at.map_or(0.0, |p| p.distance(cam.translation));
        let loud = n.loud / (1.0 + (d / 45.0).powi(2)).sqrt();
        if loud < 0.03 { continue; }
        // far things arrive late, like thunder does
        if d > 60.0 { desk.late.push((now + d / 343.0, n.what, loud, 0.95)); } else { due.push((n.what, loud, 1.0)); }
    }
    due.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (what, loud, pitch) in due {
        let (n, k, gap) = what.takes();
        // a big one is never held back by a small one just before it
        if loud < 1.1 && desk.last.get(&what).is_some_and(|t| now - t < gap) { continue; }
        desk.last.insert(what, now);
        desk.turn = desk.turn.wrapping_mul(31).wrapping_add(17);
        let (f, pitch) = (file(n, k, 1 + (desk.turn >> 3) % k), pitch * (0.92 + 0.16 * ((desk.turn % 97) as f32 / 97.0)));
        if let Some(log) = &mut desk.log { if shot.now > 0.0 { let _ = writeln!(log, "hit\t{:.3}\t{f}\t{loud:.3}\t{pitch:.3}", shot.now); } }
        if let Some(h) = desk.files.get(&f) { commands.spawn((AudioPlayer(h.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(loud)).with_speed(pitch))); }
    }
    for (l, mut s) in &mut sinks { s.set_volume(Volume::Linear(desk.level[l.0])); s.set_speed(desk.pitch[l.0]); }
    if shot.now > 0.0 || shot.path.is_none() {
        let (row, rows) = (desk.level.iter().zip(&desk.pitch).map(|(a, b)| format!("{a:.3}\t{b:.3}")).collect::<Vec<_>>().join("\t"), desk.rows);
        if let Some(log) = &mut desk.log { let _ = writeln!(log, "mix\t{rows}\t{row}"); }
        desk.rows += 1;
    }
}
