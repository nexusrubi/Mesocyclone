//! Real destruction: the wind tears buildings apart piece by piece, and what comes off flies, tumbles and lies where it lands.
use crate::{build::{Geo, Skin as Paint, WOOD}, shot::Shot, storm::Weather, town::{Ruin, Skin, Town}};
use bevy::{mesh::MeshTag, prelude::*};
use sim::{damage::{Body, Frame, Kind}, glam::{DQuat, DVec3}, storm::Rng, terrain::height};

/// Marks wreckage: the power is out.
const DEAD: u32 = 1 << 16;
const MPH: f64 = 2.23694;
/// Something that can be picked up whole: a car.
#[derive(Component)]
pub struct Loose { limit: f64 }
impl Loose { pub fn new(limit: f64) -> Self { Loose { limit } } }
/// Something rooted: a tree or a power pole. It snaps and falls with the wind.
#[derive(Component)]
pub struct Upright { limit: f64, fall: f64, axis: Vec3, stood: Quat }
impl Upright { pub fn new(limit: f64) -> Self { Upright { limit, fall: 0.0, axis: Vec3::X, stood: Quat::IDENTITY } } }
/// A flying or fallen piece. `up` lifts the drawing from the body's centre.
#[derive(Component)]
pub struct Flying { body: Body, down: f32, born: f64 }
#[derive(Resource)]
struct Splinters(Vec<Handle<Mesh>>);
#[derive(Resource)]
pub struct Wreckage { rng: Rng, due: f64, pub time: f64, count: usize }
#[cfg(target_os = "android")]
const MOST: usize = 700;
#[cfg(not(target_os = "android"))]
const MOST: usize = 4200;

pub fn plugin(app: &mut App) {
    app.insert_resource(Wreckage { rng: Rng::new(5), due: 0.0, time: 0.0, count: 0 }).add_systems(Startup, setup).add_systems(Update, (run, show).chain().run_if(resource_exists::<Weather>));
}
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    // broken boards, studs and torn sheets
    let sizes: [(Vec3, Paint); 6] = [(Vec3::new(0.045, 1.9, 0.09), (WOOD, [1.1, 0.95, 0.75])), (Vec3::new(0.045, 1.1, 0.14), (WOOD, [1.0, 0.85, 0.65])), (Vec3::new(0.02, 1.3, 0.16), (2, [0.7, 0.7, 0.66])), (Vec3::new(0.9, 0.02, 0.6), (WOOD, [1.2, 1.05, 0.85])), (Vec3::new(0.7, 0.16, 0.4), (4, [0.62, 0.30, 0.34])), (Vec3::new(0.8, 0.015, 0.3), (0, [0.13, 0.12, 0.11]))];
    commands.insert_resource(Splinters(sizes.map(|(s, p)| { let mut g = Geo::default(); g.block(-s / 2.0, s / 2.0, p); meshes.add(g.mesh()) }).to_vec()));
}
fn wind_at(w: &Weather, x: f64, z: f64, time: f64) -> DVec3 { w.storm.wind(x, z, time) }
/// Rising air inside the tornado, m/s.
fn lift(w: &Weather, p: DVec3) -> f64 {
    let s = &w.storm;
    let r = (p.x - s.x).hypot(p.z - s.z) / s.shape.core.max(1.0);
    s.power * s.shape.wind / MPH * 0.42 * (-(r - 0.7).powi(2) * 1.4).exp() * (1.0 - p.y / 260.0).max(0.0)
}
#[allow(clippy::too_many_arguments)]
fn run(mut commands: Commands, time: Res<Time>, shot: Res<Shot>, mut w: ResMut<Weather>, mut town: ResMut<Town>, mut state: ResMut<Wreckage>, skin: Option<Res<Skin>>, splinters: Res<Splinters>, mut meshes: ResMut<Assets<Mesh>>,
    mut flying: Query<(Entity, &mut Flying, &mut Transform), Without<Upright>>, mut upright: Query<(&mut Upright, &mut Transform)>, loose: Query<(Entity, &Loose, &Transform), (Without<Flying>, Without<Upright>)>, mut done: Local<bool>) {
    let Some(skin) = skin else { return };
    if town.is_empty() { return; }
    // test pictures can let the storm work for a while first
    let ahead = if *done { 0.0 } else { shot.run };
    *done = true;
    let mut left = ahead + time.delta_secs_f64().min(0.1);
    let mut fresh: Vec<(Flying, Transform, Option<(Handle<Mesh>, u32)>, Option<Entity>)> = vec![];
    while left > 0.0 {
        let dt = left.min(1.0 / 30.0);
        left -= dt;
        state.time += dt;
        state.due += dt;
        let now = state.time;
        if left > 0.0 || ahead > 0.0 { w.storm.step(dt); }
        if state.due >= 1.0 / 15.0 {
            let dt = std::mem::take(&mut state.due);
            let reach = w.storm.shape.core * 4.5 + 150.0;
            for cell in town.cells.values_mut() {
                for h in &mut cell.homes {
                    let at = h.at.translation.as_dvec3();
                    if (at.x - w.storm.x).hypot(at.z - w.storm.z) > reach { continue; }
                    let v = wind_at(&w, at.x, at.z, now) * MPH;
                    if v.length() < 62.0 { continue; }
                    let r = h.ruin.get_or_insert_with(|| {
                        let plan = crate::models::blueprint(h.model, h.scale, h.class);
                        let items: Vec<_> = plan.pieces.iter().map(|p| (p.kind, p.at.as_dvec3())).collect();
                        let frame = Frame::new(plan.class, (h.seed * 1000.0) as u64, &items);
                        Ruin { plan, frame, shown: None, dirty: false }
                    });
                    let turn = h.at.rotation.as_dquat();
                    for n in r.frame.step(turn.inverse() * v, dt) {
                        r.dirty = true;
                        let p = &r.plan.pieces[n];
                        let pos = (h.at.transform_point(p.at)).as_dvec3();
                        let heavy = match p.kind { Kind::Cover => 11.0, Kind::Glass => 14.0, Kind::Chimney => 260.0, Kind::Deck | Kind::Gable | Kind::Porch => 21.0, _ if r.plan.class == sim::damage::Class::Masonry => 95.0, _ => 32.0 };
                        let push = v / MPH;
                        // glass shatters where it is
                        if p.kind != Kind::Glass {
                            let mut g = Geo::default();
                            g.add(&p.out, &Transform::IDENTITY); g.add(&p.inside, &Transform::IDENTITY);
                            for (g, mid, half) in g.shatter(state.rng.unit() as f32) {
                                let (seed, spin) = (state.rng.unit(), DVec3::new(state.rng.unit() - 0.5, state.rng.unit() - 0.5, state.rng.unit() - 0.5));
                                let pos = h.at.transform_point(mid).as_dvec3();
                                let half = half.as_dvec3();
                                let area = 4.0 * (half.x * half.y).max(half.y * half.z).max(half.x * half.z);
                                let up = if matches!(p.kind, Kind::Cover | Kind::Deck) { 3.0 + 6.0 * seed } else { 0.5 + 2.0 * seed };
                                let body = Body { pos, vel: push * (0.16 + 0.22 * seed) + DVec3::Y * up, q: turn, om: spin * 9.0, half, sail: 1.0 / heavy, still: 0.0, seed, mass: area * heavy };
                                fresh.push((Flying { body, down: 0.0, born: now }, Transform::from_translation(pos.as_vec3()).with_rotation(h.at.rotation), Some((meshes.add(g.mesh()), h.tag | DEAD)), None));
                            }
                        }
                        let boards = match p.kind { Kind::Wall | Kind::Deck => 3, Kind::Inner | Kind::Gable => 2, Kind::Cover => 1, _ => 0 };
                        for _ in 0..boards {
                            let (a, b, c) = (state.rng.unit(), state.rng.unit(), state.rng.unit());
                            let k = if p.kind == Kind::Cover { 5 } else { (a * 5.0) as usize };
                            let half = [DVec3::new(0.03, 0.95, 0.045), DVec3::new(0.03, 0.55, 0.07), DVec3::new(0.03, 0.65, 0.08), DVec3::new(0.45, 0.03, 0.3), DVec3::new(0.35, 0.08, 0.2), DVec3::new(0.4, 0.03, 0.15)][k];
                            let body = Body { pos: pos + turn * DVec3::new((b - 0.5) * 1.6, (c - 0.5) * 1.6, 0.0), vel: push * (0.1 + 0.3 * b) + DVec3::Y * 4.0 * c, q: DQuat::from_scaled_axis(DVec3::new(a, b, c) * 6.0), om: DVec3::new(b, c, a) * 5.0, half, sail: [0.10, 0.09, 0.12, 0.09, 0.30, 0.14][k], still: 0.0, seed: c, mass: 4.0 };
                            fresh.push((Flying { body, down: 0.0, born: now }, Transform::from_translation(pos.as_vec3()), Some((splinters.0[k].clone(), DEAD)), None));
                        }
                    }
                }
            }
            for (mut u, mut t) in &mut upright {
                if u.fall >= 1.0 { continue; }
                let at = t.translation.as_dvec3();
                if u.fall == 0.0 {
                    if (at.x - w.storm.x).hypot(at.z - w.storm.z) > reach { continue; }
                    let v = wind_at(&w, at.x, at.z, now);
                    if v.length() * MPH < u.limit { continue; }
                    u.axis = Vec3::Y.cross(v.as_vec3().normalize_or(Vec3::X)).normalize_or(Vec3::X);
                    u.stood = t.rotation;
                }
                u.fall = (u.fall + dt * (0.25 + u.fall * 1.9)).min(1.0);
                t.rotation = Quat::from_axis_angle(u.axis, (u.fall * u.fall) as f32 * 1.50) * u.stood;
            }
            for (e, l, t) in &loose {
                let at = t.translation.as_dvec3();
                if (at.x - w.storm.x).hypot(at.z - w.storm.z) > reach || fresh.iter().any(|f| f.3 == Some(e)) { continue; }
                let v = wind_at(&w, at.x, at.z, now);
                if v.length() * MPH < l.limit { continue; }
                let half = DVec3::new(0.95, 0.75, 2.35);
                let seed = state.rng.unit();
                let body = Body { pos: at + DVec3::Y * 0.75, vel: v * 0.05 + DVec3::Y * 1.5, q: t.rotation.as_dquat(), om: v.cross(DVec3::Y) * -0.03, half, sail: 7.4 / 1700.0 * 2.2, still: 0.0, seed, mass: 1700.0 };
                fresh.push((Flying { body, down: 0.75, born: now }, *t, None, Some(e)));
            }
        }
        for b in flying.iter_mut().map(|f| f.1.into_inner()).chain(fresh.iter_mut().map(|f| &mut f.0)) { fly(&w, &mut b.body, now, dt); }
    }
    for (_, f, mut t) in &mut flying { if f.body.still < 0.65 || ahead > 0.0 { place(&f, &mut t); } }
    let extra = (state.count + fresh.len()).saturating_sub(MOST);
    for (f, mut t, mesh, car) in fresh {
        place(&f, &mut t);
        if let Some(e) = car { commands.entity(e).insert((f, t)); } else if let Some((m, tag)) = mesh { commands.spawn((Mesh3d(m), MeshTag::new(tag), MeshMaterial3d(skin.0.clone()), t, f)); state.count += 1; }
    }
    if extra > 0 {
        // too much lying around: the oldest and smallest go first
        let mut old: Vec<_> = flying.iter().filter(|f| f.1.down == 0.0).map(|f| (f.1.born + f.1.body.half.max_element() * 20.0 - if f.1.body.still > 0.6 { 60.0 } else { 0.0 }, f.0)).collect();
        old.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, e) in old.into_iter().take(extra) { commands.entity(e).despawn(); state.count -= 1; }
    }
}
fn fly(w: &Weather, b: &mut Body, now: f64, dt: f64) {
    let v = if b.still > 0.6 || (b.pos.x - w.storm.x).hypot(b.pos.z - w.storm.z) < 1500.0 { wind_at(w, b.pos.x, b.pos.z, now) + DVec3::Y * lift(w, b.pos) } else { DVec3::ZERO };
    b.step(v, height(b.pos.x, b.pos.z) + 0.02, dt);
}
fn place(f: &Flying, t: &mut Transform) {
    t.rotation = f.body.q.as_quat();
    t.translation = f.body.pos.as_vec3() - t.rotation * Vec3::Y * f.down;
}
/// Redraws damaged buildings from the parts that are left.
fn show(mut commands: Commands, mut town: ResMut<Town>, skin: Option<Res<Skin>>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some(skin) = skin else { return };
    if !town.cells.values().any(|c| c.homes.iter().any(|h| h.ruin.as_ref().is_some_and(|r| r.dirty))) { return; }
    for cell in town.cells.values_mut() {
        for h in &mut cell.homes {
            let Some(r) = &mut h.ruin else { continue };
            if !std::mem::take(&mut r.dirty) { continue; }
            let mut g = Geo::default();
            for (p, part) in r.plan.pieces.iter().zip(&r.frame.parts) { if !part.gone { g.add(&p.out, &Transform::IDENTITY); g.add(&p.inside, &Transform::IDENTITY); } }
            let mesh = Mesh3d(meshes.add(g.mesh()));
            match r.shown {
                Some(e) => { commands.entity(e).insert(mesh); }
                None => { r.shown = Some(commands.spawn((mesh, MeshMaterial3d(skin.0.clone()), h.at, MeshTag::new(h.tag | DEAD))).id()); for e in h.looks.drain(..) { commands.entity(e).despawn(); } }
            }
        }
    }
}
