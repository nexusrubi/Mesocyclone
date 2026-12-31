//! Kansas towns and the farms between them, built from the street plans in sim::plan. The world is the same every time.
use crate::{build::{Blueprint, Geo}, ground::layered, models::{self, MODELS}, sky::Sky, paving::{lettering, Any, Paving}, wreck::{Loose, Upright}, Focus};
use bevy::{camera::visibility::VisibilityRange, mesh::MeshTag, pbr::{ExtendedMaterial, MaterialExtension}, platform::collections::HashMap, prelude::*, render::{render_resource::{AsBindGroup, WgpuFeatures}, renderer::RenderDevice}, shader::ShaderRef, world_serialization::WorldInstanceReady};
use sim::{damage::{Class, Frame}, plan::{self, rnd, Lot, Prop, ALL}, terrain::{height, ROAD_GAP}};

pub type SkinMat = ExtendedMaterial<StandardMaterial, Skins>;
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Skins {
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    color: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    normal: Handle<Image>,
    /// x: how dark it is, 0 to 1: lamps and windows are lit.
    #[uniform(104)]
    look: Vec4,
}
impl MaterialExtension for Skins { fn fragment_shader() -> ShaderRef { "shaders/building.wesl".into() } }
#[derive(Resource)]
struct Photos(Vec<Handle<Image>>);
#[derive(Resource)]
pub struct Skin(pub Handle<SkinMat>);
/// The three levels of detail of every building model.
#[derive(Resource)]
struct Looks(Vec<[Handle<Mesh>; 3]>);
/// Bark and leaves of the near and the far tree.
#[derive(Resource)]
struct Trees([[(Handle<Mesh>, Handle<StandardMaterial>); 4]; 4]);

/// A building that can be hit, as an upright box turned by `turn`.
#[derive(Clone, Copy)]
pub struct Solid { pub x: f64, pub z: f64, pub hx: f64, pub hz: f64, pub turn: f64 }
/// Once the wind has hurt a building it is drawn on its own, from the parts still standing.
pub struct Ruin { pub plan: Blueprint, pub frame: Frame, pub shown: Option<Entity>, pub dirty: bool }
/// `tag` holds the paint (first byte) and which windows are lit (second).
pub struct Home { pub model: usize, pub scale: Vec3, pub class: Class, pub tag: u32, pub at: Transform, pub seed: f64, pub chunk: usize, pub ruin: Option<Ruin>, pub looks: Vec<Entity> }
impl Home {
    pub fn blueprint(&self) -> Blueprint { models::blueprint(self.model, self.scale, self.class) }
    pub fn solid(&self) -> Solid { let (t, s) = (self.at.translation, (MODELS[self.model].hi - MODELS[self.model].lo) * self.scale.abs()); Solid { x: t.x as f64, z: t.z as f64, hx: s.x as f64 * 0.47, hz: s.z as f64 * 0.47, turn: self.at.rotation.to_euler(EulerRot::YXZ).0 as f64 } }
}
/// A tree or car. It only becomes a real object while the player is near; far away it is part of its block's mesh.
pub struct Thing { tree: bool, at: Transform, kind: usize, limit: f64, chunk: usize, entity: Option<Entity> }
pub struct Chunk { pub entity: Entity, pub dirty: bool, near: bool, mid: Vec2 }
pub struct Cell { pub made: Vec<Entity>, /** Street lamp heads. */ lamps: Vec<Vec3>, pub homes: Vec<Home>, pub things: Vec<Thing>, pub chunks: Vec<Chunk>, pub town: Option<usize> }
#[derive(Resource, Default)]
pub struct Town { pub cells: HashMap<(i32, i32), Cell> }
impl Town { pub fn is_empty(&self) -> bool { self.cells.is_empty() } }
/// How far a model is drawn, in metres: from, to.
#[derive(Component, Clone, Copy)]
pub struct Seen(pub f32, pub f32);
const CARS: [&str; 5] = ["silverado", "xt6", "elantra", "nissanz", "silverado"];
/// Models too heavy to use often.
const SPECIAL: [&str; 2] = ["bronco", "cybertruck"];

pub fn plugin(app: &mut App) {
    app.add_plugins(MaterialPlugin::<SkinMat>::default()).init_resource::<Town>().add_systems(Startup, load).add_systems(Update, (skins.run_if(not(resource_exists::<Skin>)), lamps.run_if(resource_exists::<Skin>), cells, chunks).chain()).add_observer(limit_range);
}
fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Photos((0..6).flat_map(|i| ["d", "n", "r"].map(|k| server.load(format!("build/{i}_{k}.jpg")))).collect()));
    let part = |file: &str, mesh: usize| {
        let f = format!("world/{file}.glb");
        (server.load(GltfAssetLabel::Primitive { mesh, primitive: 0 }.from_asset(f.clone())), server.load(format!("{f}#Material{mesh}/std")))
    };
    commands.insert_resource(Trees(["oak", "maple", "cedar", "poplar"].map(|t| { let far = format!("{t}_far"); [part(t, 0), part(t, 1), part(&far, 0), part(&far, 1)] })));
}
fn skins(mut commands: Commands, photos: Res<Photos>, device: Res<RenderDevice>, mut images: ResMut<Assets<Image>>, mut mats: ResMut<Assets<SkinMat>>, mut meshes: ResMut<Assets<Mesh>>) {
    let Some((_, normal)) = layered(&photos.0, &mut images) else { return };
    let color = images.add(models::sheets(device.features().contains(WgpuFeatures::TEXTURE_COMPRESSION_BC)));
    let base = StandardMaterial { reflectance: 0.35, double_sided: true, cull_mode: None, ..default() };
    commands.insert_resource(Skin(mats.add(ExtendedMaterial { base, extension: Skins { color, normal, look: Vec4::ZERO } })));
    commands.insert_resource(Looks(MODELS.iter().map(|m| m.looks.each_ref().map(|g| meshes.add(g.clone().mesh()))).collect()));
}
/// One of the few real lights that follow the player from lamp to lamp.
#[derive(Component)]
struct Street;
#[cfg(target_os = "android")]
const LIGHTS: usize = 6;
#[cfg(not(target_os = "android"))]
const LIGHTS: usize = 18;
/// Windows and street lamps light up at dusk.
#[allow(clippy::too_many_arguments)]
fn lamps(mut commands: Commands, sky: Res<Sky>, skin: Res<Skin>, paving: Option<Res<Paving>>, town: Res<Town>, focus: Res<Focus>, cam: Single<&Transform, (With<Camera3d>, Without<Street>)>, mut mats: ResMut<Assets<SkinMat>>, mut plain: ResMut<Assets<StandardMaterial>>, mut lights: Query<(Entity, &mut SpotLight, &mut Transform), With<Street>>) {
    if let Some(p) = &paving && let Some(mut m) = plain.get_mut(&p.glow) { m.emissive = LinearRgba::rgb(1.0, 0.78, 0.48) * (0.5 + 15.0 * sky.night); }
    if sky.night < 0.05 { for (e, ..) in &lights { commands.entity(e).despawn(); } }
    else if lights.is_empty() { for _ in 0..LIGHTS { commands.spawn((Street, SpotLight { color: Color::srgb(1.0, 0.80, 0.52), range: 26.0, radius: 0.2, inner_angle: 0.7, outer_angle: 1.25, ..default() }, Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)))); } }
    else {
        let eye = focus.0.lerp(cam.translation + cam.forward() * 25.0, 0.5);
        let mut near: Vec<_> = town.cells.values().flat_map(|c| &c.lamps).map(|p| (p.distance_squared(eye), *p)).filter(|p| p.0 < 200.0 * 200.0).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for ((_, mut l, mut t), n) in lights.iter_mut().zip(0..) {
            l.intensity = if n < near.len() { 1_300_000.0 * sky.night } else { 0.0 };
            if let Some(p) = near.get(n) { t.translation = p.1; }
        }
    }
    if mats.get(&skin.0).is_some_and(|m| (m.extension.look.x - sky.night).abs() > 0.02) && let Some(m) = mats.get_mut(&skin.0) { m.into_inner().extension.look.x = sky.night; }
}
/// Once a model has loaded, tells each of its parts how far away it should be drawn.
fn limit_range(on: On<WorldInstanceReady>, seen: Query<&Seen>, kids: Query<&Children>, meshes: Query<(), With<Mesh3d>>, mut commands: Commands) {
    let Ok(&seen) = seen.get(on.entity) else { return };
    for e in kids.iter_descendants(on.entity).filter(|&e| meshes.contains(e)) { commands.entity(e).insert(range(seen)); }
}
fn range(Seen(a, b): Seen) -> VisibilityRange { VisibilityRange { start_margin: a..a * 1.1, end_margin: b..b * 1.1, use_aabb: false } }

const CHUNK: f64 = 100.0;
/// Builds the map cells around the player and drops the ones left behind.
fn cells(mut commands: Commands, focus: Res<Focus>, paving: Option<Res<Paving>>, skin: Option<Res<Skin>>, looks: Option<Res<Looks>>, mut meshes: ResMut<Assets<Mesh>>, mut town: ResMut<Town>) {
    let (Some(paving), Some(skin), Some(looks)) = (paving, skin, looks) else { return };
    let c = plan::cell(focus.0.x as f64, focus.0.z as f64);
    town.cells.retain(|k, v| {
        let keep = (k.0 - c.0).abs() <= 2 && (k.1 - c.1).abs() <= 2;
        if !keep { for e in v.made.iter().chain(v.chunks.iter().map(|c| &c.entity)).chain(v.homes.iter().filter_map(|h| h.ruin.as_ref()?.shown.as_ref())).chain(v.things.iter().filter_map(|t| t.entity.as_ref())).chain(v.homes.iter().flat_map(|h| &h.looks)) { commands.entity(*e).try_despawn(); } }
        keep
    });
    let first = town.cells.is_empty();
    // the nearest missing cell; one per frame once the game is running
    let mut want: Vec<_> = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (c.0 + i, c.1 + j))).filter(|k| !town.cells.contains_key(k)).collect();
    want.sort_by_key(|k| (k.0 - c.0).abs() + (k.1 - c.1).abs());
    for k in want.into_iter().take(if first { 9 } else { 1 }) {
        let cell = make(&mut commands, &paving, &skin, &looks, &mut meshes, k);
        town.cells.insert(k, cell);
    }
}
fn make(commands: &mut Commands, paving: &Paving, skin: &Skin, looks: &Looks, meshes: &mut Assets<Mesh>, (i, j): (i32, i32)) -> Cell {
    let (x0, z0, k) = (i as f64 * ROAD_GAP, j as f64 * ROAD_GAP, plan::kind_fast(i, j));
    let here = Transform::from_xyz(x0 as f32, 0.0, z0 as f32);
    let (fixed, p) = (&paving.plans[k], &ALL[k]);
    let mut made = vec![];
    for (mesh, mat) in &fixed.parts {
        let mut e = commands.spawn((Mesh3d(mesh.clone()), here));
        match mat { Any::Pave(m) => e.insert(MeshMaterial3d(m.clone())), Any::Plain(m) => e.insert(MeshMaterial3d(m.clone())) };
        made.push(e.id());
    }
    let name = plan::town(i, j);
    if let Some(n) = name {
        let (signs, tank) = lettering(k, n);
        for (m, mat) in [(signs, &paving.signs), (tank, &paving.names)] { made.push(commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(mat.clone()), here)).id()); }
    }
    let (mut homes, mut things, mut lamps): (Vec<Home>, _, _) = (vec![], vec![], vec![]);
    let across = (ROAD_GAP / CHUNK) as usize;
    let q = |v: f64| (((v + ROAD_GAP / 2.0) / CHUNK).max(0.0) as usize).min(across - 1);
    for l in &p.lots {
        let (x, z) = (x0 + l.x, z0 + l.z);
        let at = Transform::from_xyz(x as f32, height(x, z) as f32 + 0.02, z as f32).with_rotation(Quat::from_rotation_y(l.turn as f32));
        let r = |k: f64| rnd(x, z, 31.0 + k);
        let used = |m: usize| homes.iter().filter(|h| h.model == m).fold((0.0, 0.0), |n, h| { let d = h.at.translation.distance(at.translation); (n.0 + if d < 30.0 { 2.5 } else if d < 75.0 { 1.0 } else { 0.0 }, n.1 + 1.0) });
        let (model, scale) = models::choose(l.what, l.size, r, used);
        let painted = matches!(l.what, Lot::House | Lot::Farmhouse | Lot::Garage);
        let tag = if painted { (r(1.0) * 12.0) as u32 } else { 0 } | ((r(2.0) * 255.0) as u32) << 8;
        let place = at.with_scale(scale);
        let entities = (0..3).map(|n| commands.spawn((Mesh3d(looks.0[model][n].clone()), MeshMaterial3d(skin.0.clone()), place, MeshTag::new(tag), detail(n))).id()).collect();
        homes.push(Home { model, scale, class: models::class(MODELS[model].name, r(3.0)), tag, at, seed: rnd(x, z, 31.0), chunk: q(l.z) * across + q(l.x), ruin: None, looks: entities });
    }
    let chunks = (0..across * across).map(|n| {
        let mid = |k: usize, o: f64| (o - ROAD_GAP / 2.0 + (k as f64 + 0.5) * CHUNK) as f32;
        Chunk { entity: commands.spawn((MeshMaterial3d(skin.0.clone()), Transform::default(), Visibility::default())).id(), dirty: true, near: false, mid: Vec2::new(mid(n % across, x0), mid(n / across, z0)) }
    }).collect();
    for s in &p.props {
        let (x, z) = (x0 + s.x, z0 + s.z);
        let ground = height(x, z) as f32;
        let at = Transform::from_xyz(x as f32, ground, z as f32).with_rotation(Quat::from_rotation_y(s.turn as f32));
        let r = |k: f64| rnd(x, z, k);
        match s.what {
            Prop::Tree => {
                let size = 0.66 + 0.68 * r(3.0) as f32;
                // cedars make up the farm windbreaks; towns have a mix
                let kind = match r(11.0) { v if name.is_none() && v < 0.45 => 2, v if v < 0.42 => 0, v if v < 0.72 => 1, v if v < 0.86 => 2, _ => 3 };
                things.push(Thing { tree: true, at: at.with_scale(Vec3::new(size, size * (0.9 + 0.25 * r(4.0) as f32), size)), kind, limit: 88.0 + 55.0 * r(5.0), chunk: q(s.z) * across + q(s.x), entity: None });
            }
            Prop::Car => {
                let kind = if r(6.0) < 0.05 { CARS.len() + (r(7.0) * 2.0) as usize } else { (r(8.0) * CARS.len() as f64) as usize };
                let up = plan::pave(x, z).1 as f32;
                things.push(Thing { tree: false, at: at.with_translation(Vec3::new(x as f32, ground + up, z as f32)), kind, limit: 96.0 + 40.0 * r(9.0), chunk: q(s.z) * across + q(s.x), entity: None });
            }
            Prop::Lamp => lamps.push(at.transform_point(Vec3::new(0.0, 7.9, 2.6))),
            Prop::Pole => made.push(commands.spawn((Mesh3d(fixed.pole.clone()), MeshMaterial3d(paving.paint.clone()), at, Upright::new(92.0 + 40.0 * r(5.0)))).id()),
            _ => {}
        }
    }
    Cell { made, lamps, homes, things, chunks, town: name }
}
/// Real trees and cars near the player; one light mesh per block for the trees beyond.
#[allow(clippy::too_many_arguments)]
fn chunks(mut commands: Commands, server: Res<AssetServer>, trees: Res<Trees>, mut town: ResMut<Town>, mut meshes: ResMut<Assets<Mesh>>, shot: Res<crate::shot::Shot>, focus: Res<Focus>, moved: Query<&Transform, Or<(With<Upright>, With<Loose>)>>) {
    let f = focus.0.xz();
    let eye = shot.view().map_or(f, |c| f + Vec2::new(c[0], c[2]));
    let mut budget = if shot.path.is_some() || focus.is_added() { 100_000 } else { 2 };
    for cell in town.cells.values_mut() {
        let Cell { things, chunks, .. } = cell;
        for (n, c) in chunks.iter_mut().enumerate() {
            let d = c.mid.distance(f).min(c.mid.distance(eye));
            let near = d < if c.near { *REACH + 60.0 } else { *REACH };
            if near == c.near && !c.dirty { continue; }
            if budget == 0 { return; }
            let mut g = Geo::default();
            for t in things.iter_mut().filter(|t| t.chunk == n) {
                if near && t.entity.is_none() { t.entity = Some(spawn(&mut commands, &server, &trees, t)); }
                if !near && let Some(e) = t.entity.take() { if let Ok(m) = moved.get(e) { if m.rotation.angle_between(t.at.rotation) > 0.2 { t.limit = 1e9; } t.at = *m; } commands.entity(e).despawn(); }
                if !near && t.tree { let mut o = Geo::default(); let p = t.at.translation; o.far_tree(Vec3::ZERO, t.at.scale.x, t.kind, (p.x * 0.37 + p.z * 0.11).fract().abs()); g.add(&o, &t.at.with_scale(Vec3::ONE)); }
            }
            (c.near, c.dirty) = (near, false);
            if g.pos.is_empty() { commands.entity(c.entity).remove::<Mesh3d>(); continue; }
            budget -= 1;
            commands.entity(c.entity).insert(Mesh3d(meshes.add(g.mesh())));
        }
    }
}
static REACH: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| std::env::var("MESO_NEAR").ok().and_then(|v| v.parse().ok()).unwrap_or(NEAR));
/// Distances at which each version of a building is drawn.
fn detail(n: usize) -> VisibilityRange {
    let (a, b) = [(0.0, *REACH * 0.3), (*REACH * 0.3, *REACH), (*REACH, 6000.0)][n];
    VisibilityRange { start_margin: a..a, end_margin: b..b, use_aabb: false }
}
/// Full detail within this many metres.
#[cfg(target_os = "android")]
const NEAR: f32 = 170.0;
#[cfg(not(target_os = "android"))]
const NEAR: f32 = 260.0;
fn spawn(commands: &mut Commands, server: &AssetServer, trees: &Trees, t: &Thing) -> Entity {
    if t.tree {
        let mut e = commands.spawn((t.at, Visibility::default(), Upright::new(t.limit)));
        for (n, (mesh, mat)) in trees.0[t.kind].iter().enumerate() { e.with_child((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), range(if n < 2 { Seen(0.0, 60.0) } else { Seen(60.0, 900.0) }))); }
        return e.id();
    }
    let special = t.kind >= CARS.len();
    let name = if special { SPECIAL[t.kind - CARS.len()] } else { CARS[t.kind] };
    let model = |f: String| WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(format!("world/{f}.glb"))));
    let mut e = commands.spawn((t.at, Visibility::default(), Loose::new(t.limit)));
    e.with_child((model(name.into()), Transform::default(), Seen(0.0, if special { 120.0 } else { 38.0 })));
    if !special { e.with_child((model(format!("{name}_far")), Transform::default(), Seen(38.0, 450.0))); }
    e.id()
}
