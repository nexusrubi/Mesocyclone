//! The player's vehicle: runs the physics, moves the wheels, flaps and spikes to match, and follows it with the camera.
use crate::{shot::Shot, sky::Sky, Focus};
use bevy::prelude::*;
use sim::{car::{Car, Input}, vehicles::{by_id, Part}};

const DT: f64 = 1.0 / 120.0;
#[derive(Component)]
pub struct Drive { pub car: Car, left: f64, /** Gas, brake, steering and hand brake from a touch screen. */ pub pad: [f64; 4] }
/// The vehicle the player wants to drive.
#[derive(Resource)]
pub struct Garage(pub String);
/// Lamps and shine are on.
#[derive(Component)]
struct Finished;
/// Moving parts found inside the model once it has loaded.
#[derive(Component, Default)]
struct Rig { ready: bool, wheels: Vec<(Entity, Transform, usize)>, flaps: Vec<(Entity, Vec3, Part, Vec3, f64)>, spikes: Vec<(Entity, Vec3, usize)>, blades: Option<(Entity, Quat)> }

pub fn plugin(app: &mut App) { app.init_resource::<Switch>().add_systems(Startup, setup).add_systems(Update, swap.before(simulate).run_if(resource_exists::<Garage>)).add_systems(Update, (finish, lamps).chain()).add_systems(Update, (keys, simulate, rig, pose, camera).chain()); }

fn setup(mut commands: Commands, server: Res<AssetServer>, shot: Res<Shot>) {
    let spec = by_id(&shot.car).unwrap_or(&sim::vehicles::VEHICLES[2]);
    let mut car = Car::new(spec, -1.85, std::env::var("MESO_START").ok().and_then(|v| v.parse().ok()).unwrap_or(-62.0), 0.0);
    // test pictures can start with the vehicle locked down
    if std::env::var("MESO_DEPLOY").is_ok() { for _ in 0..240 { car.step(DT); } let _ = car.toggle_deploy(); for _ in 0..2640 { car.step(DT); } }
    commands.insert_resource(Garage(spec.id.into()));
    roll_out(&mut commands, &server, car);
}
fn roll_out(commands: &mut Commands, server: &AssetServer, car: Car) {
    let spec = car.spec;
    commands.spawn((Drive { car, left: 0.0, pad: [0.0; 4] }, Rig::default(), WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(format!("cars/{}.glb", spec.id)))), Transform::default()));
}
/// Changes vehicle on the spot.
fn swap(mut commands: Commands, server: Res<AssetServer>, garage: Res<Garage>, cars: Query<(Entity, &Drive)>) {
    let (Ok((e, d)), Some(spec)) = (cars.single(), by_id(&garage.0)) else { return };
    if d.car.spec.id == spec.id { return; }
    let f = d.car.fwd();
    commands.entity(e).despawn();
    roll_out(&mut commands, &server, Car::new(spec, d.car.pos.x, d.car.pos.z, f.x.atan2(f.z)));
}
/// Finish for the player's vehicle: a little more shine on the paint, and lamps that really glow. Two headlights light the road.
fn finish(mut commands: Commands, cars: Query<(Entity, &Rig, &Drive), Without<Finished>>, kids: Query<&Children>, mats: Query<&MeshMaterial3d<StandardMaterial>>, mut all: ResMut<Assets<StandardMaterial>>, mut meshes: ResMut<Assets<Mesh>>) {
    for (root, rig, d) in &cars {
        if !rig.ready { continue; }
        commands.entity(root).insert(Finished);
        let ids: bevy::platform::collections::HashSet<_> = kids.iter_descendants(root).filter_map(|e| mats.get(e).ok().map(|m| m.0.id())).collect();
        for id in ids {
            let Some(mut m) = all.get_mut(id) else { continue };
            if m.emissive.red + m.emissive.green + m.emissive.blue > 0.2 { m.emissive = m.emissive * 7.0; }
            let paint = m.alpha_mode == AlphaMode::Opaque && m.perceptual_roughness < 0.6 && m.metallic > 0.2 && m.metallic < 0.9;
            if paint { m.perceptual_roughness *= 0.85; }
        }
        let h = d.car.spec.hull;
        // Dominator 3 has three round lamps behind each corner grille
        if d.car.spec.id == "d3" {
            let (bulb, hot) = (meshes.add(Sphere::new(0.034)), all.add(StandardMaterial { emissive: LinearRgba::rgb(60.0, 55.0, 46.0), ..default() }));
            for side in [-1.0, 1.0] { for at in [Vec3::new(0.725, 1.10, 2.71), Vec3::new(0.715, 0.95, 2.78), Vec3::new(0.62, 0.60, 3.01)] {
                let e = commands.spawn((Mesh3d(bulb.clone()), MeshMaterial3d(hot.clone()), Transform::from_translation(at * Vec3::new(side, 1.0, 1.0)))).id();
                commands.entity(root).add_child(e);
            } }
        }
        // the beams themselves show a little in dust and rain
        let shine = all.add(StandardMaterial { base_color: Color::WHITE, unlit: true, alpha_mode: AlphaMode::Add, cull_mode: None, fog_enabled: false, ..default() });
        let (beam, tail) = (meshes.add(cone()), meshes.add(Cuboid::new(0.16, 0.07, 0.03)));
        let red = all.add(StandardMaterial { base_color: Color::srgb(0.25, 0.01, 0.01), ..default() });
        for side in [-1.0, 1.0] {
            let at = Vec3::new(side * h.x as f32 * 0.72, 1.0, h.z as f32 + 0.1);
            let way = Transform::from_translation(at).looking_at(at + Vec3::new(side * 0.05, -0.075, 1.0), Vec3::Y);
            let lamp = commands.spawn((Lamp::Head, SpotLight { color: Color::srgb(1.0, 0.94, 0.84), intensity: 0.0, range: 130.0, radius: 0.08, inner_angle: 0.10, outer_angle: 0.50, ..default() }, way)).id();
            let ray = commands.spawn((Lamp::Beam, Mesh3d(beam.clone()), MeshMaterial3d(shine.clone()), way, Visibility::Hidden, bevy::light::NotShadowCaster)).id();
            let back = Vec3::new(side * h.x as f32 * 0.80, 1.02, -h.z as f32 - 0.02);
            let glow = commands.spawn((Lamp::Tail, Mesh3d(tail.clone()), MeshMaterial3d(red.clone()), Transform::from_translation(back))).id();
            let light = commands.spawn((Lamp::Tail, PointLight { color: Color::srgb(1.0, 0.05, 0.03), intensity: 0.0, range: 9.0, ..default() }, Transform::from_translation(back - Vec3::Z * 0.35))).id();
            commands.entity(root).add_children(&[lamp, ray, glow, light]);
        }
        commands.insert_resource(Tails(red));
    }
}
#[derive(Component, Clone, Copy, PartialEq)]
enum Lamp { Head, Beam, Tail }
#[derive(Resource)]
struct Tails(Handle<StandardMaterial>);
/// Headlight switch: automatic, on or off.
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub enum Switch { #[default] Auto, On, Off }
impl Switch { pub fn next(self) -> Self { match self { Switch::Auto => Switch::On, Switch::On => Switch::Off, Switch::Off => Switch::Auto } } }
/// A long cone, bright at the lamp and fading out.
fn cone() -> Mesh {
    let (mut pos, mut col, mut idx) = (vec![], vec![], vec![]);
    const N: u32 = 20;
    for (z, r, a) in [(0.1f32, 0.07f32, 0.030f32), (3.0, 0.62, 0.012), (9.0, 1.7, 0.004), (20.0, 3.6, 0.0)] {
        for k in 0..=N { let t = k as f32 / N as f32 * std::f32::consts::TAU; pos.push([t.cos() * r, t.sin() * r * 0.6, -z]); col.push([1.0, 0.94, 0.82, a]); }
    }
    for j in 0..3 { for k in 0..N { let a = j * (N + 1) + k; idx.extend([a, a + 1, a + N + 2, a, a + N + 2, a + N + 1]); } }
    let n = pos.len();
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n]).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col).with_inserted_indices(bevy::mesh::Indices::U32(idx))
}
#[allow(clippy::type_complexity)]
fn lamps(sky: Res<Sky>, keys: Res<ButtonInput<KeyCode>>, mut switch: ResMut<Switch>, tails: Option<Res<Tails>>, cars: Query<&Drive>, mut mats: ResMut<Assets<StandardMaterial>>, mut lamps: Query<(&Lamp, Option<&mut SpotLight>, Option<&mut PointLight>, &mut Visibility)>) {
    if keys.just_pressed(KeyCode::KeyH) { *switch = switch.next(); }
    let on = match *switch { Switch::Auto => sky.night > 0.05, Switch::On => true, Switch::Off => false } as u8 as f32;
    let brake = cars.iter().any(|d| d.car.input.brake > 0.05 || d.car.input.hand) as u8 as f32;
    for (l, head, tail, mut seen) in &mut lamps {
        if let Some(mut s) = head { s.intensity = on * 1.3e7; }
        if let Some(mut p) = tail { p.intensity = (on * 0.12 + brake) * 16_000.0; }
        if *l == Lamp::Beam { *seen = if on * sky.night > 0.3 { Visibility::Inherited } else { Visibility::Hidden }; }
    }
    if let Some(t) = tails && let Some(mut m) = mats.get_mut(&t.0) { m.emissive = LinearRgba::rgb(on * 2.2 + brake * 9.0, 0.03 * brake, 0.02 * brake); }
}
fn keys(keys: Res<ButtonInput<KeyCode>>, shot: Res<Shot>, mut cars: Query<&mut Drive>) {
    let on = |a, b| keys.pressed(a) || keys.pressed(b);
    let axis = |p: bool, m: bool| p as i32 as f64 - m as i32 as f64;
    for mut d in &mut cars {
        let (up, down, v) = (on(KeyCode::KeyW, KeyCode::ArrowUp), on(KeyCode::KeyS, KeyCode::ArrowDown), d.car.speed());
        // the brake key turns into reverse once stopped
        let back = down && v < 0.8;
        d.car.input = Input { gas: if back { -0.7 } else { axis(up, false) }, brake: axis(down && !back, false), steer: axis(on(KeyCode::KeyA, KeyCode::ArrowLeft), on(KeyCode::KeyD, KeyCode::ArrowRight)), hand: keys.pressed(KeyCode::Space) };
        let ([gas, brake, steer, hand], mut i) = (d.pad, d.car.input);
        if brake > 0.0 && v < 0.8 { i.gas = -0.7 * brake; } else { i.gas = if gas > 0.0 { gas } else { i.gas }; i.brake = i.brake.max(brake); }
        i.steer = (i.steer + steer).clamp(-1.0, 1.0);
        i.hand |= hand > 0.5;
        d.car.input = i;
        if let Some(g) = shot.gas { d.car.input = Input { gas: g, steer: ((d.car.pos.x + 1.85) * -0.05 - d.car.fwd().x * 0.8).clamp(-0.3, 0.3), ..d.car.input }; }
        if keys.just_pressed(KeyCode::KeyR) { d.car.repair(); }
        if keys.just_pressed(KeyCode::KeyE) { let _ = d.car.toggle_deploy(); }
    }
}
fn simulate(time: Res<Time>, weather: Option<Res<crate::storm::Weather>>, mut cars: Query<&mut Drive>, mut focus: ResMut<Focus>) {
    for mut d in &mut cars {
        d.left = (d.left + time.delta_secs_f64()).min(0.1);
        if let Some(w) = &weather { d.car.wind = w.storm.on_vehicle(d.car.pos, time.elapsed_secs_f64(), d.car.torn); }
        while d.left >= DT { d.left -= DT; d.car.step(DT); }
        focus.0 = d.car.pos.as_vec3();
    }
}
fn rig(mut cars: Query<(Entity, &Drive, &mut Rig)>, kids: Query<&Children>, names: Query<(&Name, &Transform, &ChildOf)>) {
    for (root, d, mut rig) in &mut cars {
        if rig.ready { continue; }
        for e in kids.iter_descendants(root) {
            let Ok((name, t, parent)) = names.get(e) else { continue };
            let in_wheel = names.get(parent.parent()).is_ok_and(|p| p.0.starts_with("Wheel"));
            let n = name.as_str().replace('_', " ");
            if n.starts_with("Wheel") && !in_wheel && !n.contains('.') {
                let near = |p: &sim::glam::DVec3| p.as_vec3().distance_squared(t.translation);
                let i = (0..d.car.spec.wheels.len()).min_by(|&a, &b| near(&d.car.spec.wheels[a]).total_cmp(&near(&d.car.spec.wheels[b]))).unwrap();
                rig.wheels.push((e, *t, i));
            }
            match n.as_str() {
                "Left flap" => rig.flaps.push((e, t.translation, Part::Sides, Vec3::new(0.133, -0.325, 0.0), 1.0)),
                "Right flap" => rig.flaps.push((e, t.translation, Part::Sides, Vec3::new(-0.133, -0.325, 0.0), -1.0)),
                "Front flap" => rig.flaps.push((e, t.translation, Part::Front, Vec3::new(0.0, -0.325, 0.1235), 0.0)),
                "Wind blades" => rig.blades = Some((e, t.rotation)),
                _ => {}
            }
            if let Some(i) = d.car.spec.spikes.iter().position(|s| s.node.is_some_and(|k| k.replace('_', " ") == n)) { rig.spikes.push((e, t.translation, i)); }
            rig.ready = !rig.wheels.is_empty();
        }
        if rig.ready { info!("{}: {} wheels, {} flaps, {} spikes", d.car.spec.name, rig.wheels.len(), rig.flaps.len(), rig.spikes.len()); }
    }
}
fn pose(time: Res<Time>, mut cars: Query<(&Drive, &Rig, &mut Transform)>, mut parts: Query<&mut Transform, Without<Drive>>) {
    for (d, rig, mut root) in &mut cars {
        let c = &d.car;
        root.rotation = c.q.as_quat();
        root.translation = (c.pos - c.q * c.com).as_vec3();
        for &(e, home, i) in &rig.wheels {
            let (Ok(mut t), w) = (parts.get_mut(e), &c.wheels[i]) else { continue };
            t.translation.y = home.translation.y - w.h.clamp(-0.16, c.spec.lift + 0.16) as f32;
            t.rotation = Quat::from_rotation_y(if w.front { c.steer as f32 } else { 0.0 }) * Quat::from_rotation_x((w.spin % std::f64::consts::TAU) as f32) * home.rotation;
        }
        for &(e, home, part, way, side) in &rig.flaps {
            let mut v = c.part(part);
            if side != 0.0 && c.lead != 0.0 { v = (v * 1.3 - if side == c.lead { 0.0 } else { 0.3 }).clamp(0.0, 1.0); }
            // heavy flaps: slow start, hard stop
            if let Ok(mut t) = parts.get_mut(e) { t.translation = home + way * (v * v * (2.2 - 1.2 * v)) as f32; }
        }
        for &(e, home, i) in &rig.spikes {
            let (s, v) = (&c.spec.spikes[i], c.part(Part::Spikes(c.spec.spikes[i].stage)));
            // snapped off: only the stub in the housing is left
            let v = if c.torn { 0.0 } else { v };
            if let Ok(mut t) = parts.get_mut(e) { t.translation = home + s.dir.normalize().as_vec3() * (s.len * v * v * (3.0 - 2.0 * v)) as f32; }
        }
        if let Some((e, home)) = rig.blades && let Ok(mut t) = parts.get_mut(e) { t.rotation = home * Quat::from_rotation_z(time.elapsed_secs() * (2.0 + c.wind.length() as f32).min(40.0)); }
    }
}
fn camera(time: Res<Time>, inside: Option<Res<crate::funnel::Inside>>, shot: Res<Shot>, cars: Query<&Drive>, mut cam: Single<&mut Transform, With<Camera3d>>, mut smooth: Local<Option<Vec3>>) {
    let Ok(d) = cars.single() else { return };
    let c = &d.car;
    let at = c.pos.as_vec3();
    // strong wind shakes the camera
    let (t, k) = (time.elapsed_secs(), ((c.wind.length() as f32 * 2.237 - 70.0) / 130.0).clamp(0.0, 1.0) * 0.10 + inside.map_or(0.0, |i| i.0) * 0.12);
    let shake = Vec3::new((t * 31.0).sin() + (t * 47.0).cos(), (t * 37.0).cos() + (t * 23.0).sin(), (t * 41.0).sin()) * k;
    if let Some([x, y, z, tx, ty, tz]) = shot.view() {
        // videos can keep the camera on the world instead of the vehicle
        let base = if shot.path_keys.is_empty() || shot.gas.is_some() { at.with_y((at.y - 1.2).max(0.0) * 0.8) } else { Vec3::new(-1.85, 0.0, -62.0) };
        cam.translation = base + Vec3::new(x, y, z);
        cam.look_at(base + Vec3::new(tx, ty, tz) + if !shot.video() { Vec3::ZERO } else { shake }, Vec3::Y);
        return;
    }
    // in the air it keeps looking the same way while the vehicle tumbles
    let f = if c.out.air && smooth.is_some() { (at - cam.translation).with_y(0.0).normalize_or(Vec3::Z) } else { c.fwd().as_vec3().with_y(0.0).normalize_or(Vec3::Z) };
    let want = at - f * (7.6 + c.speed().abs() as f32 * 0.05) + Vec3::Y * 2.1;
    let mut p = smooth.unwrap_or(want);
    // trails the heading, never the position, so speed doesn't leave it behind
    p = p.lerp(want, 1.0 - (-time.delta_secs() * 9.0).exp());
    p.y = p.y.max(sim::terrain::height(p.x as f64, p.z as f64) as f32 + 0.7);
    *smooth = Some(p);
    cam.translation = p;
    cam.look_at(at + f * 3.0 + Vec3::Y * 0.7 + shake, Vec3::Y);
}
