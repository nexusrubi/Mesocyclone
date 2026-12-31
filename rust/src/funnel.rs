//! The tornado as particles: every puff is carried by the wind (inflow, spin, updraft) and lit by the sun. The motion itself is in funnel.wesl.
use crate::{sky::Sky, storm::Weather};
use bevy::{asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, light::NotShadowCaster, mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology}, pbr::{MaterialPipeline, MaterialPipelineKey}, prelude::*, render::render_resource::*, shader::ShaderRef};
use sim::storm::Rng;

#[derive(Clone, Copy, Debug, Default, ShaderType)]
struct Look { gnd_top: Vec4, shape: Vec4, look: Vec4, form: Vec4, sun: Vec4, state: Vec4, light: Vec4, flash: Vec4 }
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Puffs {
    #[uniform(0)]
    u: Look,
    #[texture(1)]
    #[sampler(2)]
    map: Handle<Image>,
}
impl Material for Puffs {
    fn vertex_shader() -> ShaderRef { "shaders/funnel.wesl".into() }
    fn fragment_shader() -> ShaderRef { "shaders/funnel.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Premultiplied }
    fn enable_prepass() -> bool { false }
    fn enable_shadows() -> bool { false }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        d.vertex.buffers = vec![layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0), Mesh::ATTRIBUTE_COLOR.at_shader_location(1)])?];
        Ok(())
    }
}
/// The solid heart of the tornado: nothing behind it can be seen. The puffs above soften its edge.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Heart {
    #[uniform(0)]
    u: Look,
}
impl Material for Heart {
    fn vertex_shader() -> ShaderRef { "shaders/heart.wesl".into() }
    fn fragment_shader() -> ShaderRef { "shaders/heart.wesl".into() }
    fn enable_prepass() -> bool { false }
    fn enable_shadows() -> bool { false }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        d.vertex.buffers = vec![layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?];
        Ok(())
    }
}
#[derive(Component)]
struct Core;
/// Drawn in depth slices, far to near, so near puffs cover far ones.
const SLABS: usize = 4;
#[derive(Component)]
struct Slab(usize);

pub fn plugin(app: &mut App) { app.add_plugins((MaterialPlugin::<Puffs>::default(), MaterialPlugin::<Heart>::default())).add_systems(Startup, setup).add_systems(Update, update); }
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut images: ResMut<Assets<Image>>, mut mats: ResMut<Assets<Puffs>>, mut hearts: ResMut<Assets<Heart>>) {
    // funnel, debris cloud, wall cloud, scud, inflow dust, solid debris
    let counts = [15000, 4800, 2200, 320, 700, 300];
    let mut r = Rng::new(7);
    let mut kinds: Vec<usize> = counts.iter().enumerate().flat_map(|(k, &n)| std::iter::repeat_n(k, n)).collect();
    for j in (1..kinds.len()).rev() { kinds.swap(j, (r.unit() * (j + 1) as f64) as usize); }
    kinds.sort_by_key(|&k| k != 2);
    let (mut pos, mut seed, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for k in kinds {
        let s = [0; 4].map(|_| r.unit() as f32);
        let b = pos.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { pos.push([x, y, k as f32]); seed.push(s); }
        idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    let mesh = meshes.add(Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, seed).with_inserted_indices(Indices::U32(idx)));
    // x: around, y: up, z: 0 the funnel, 1 the debris cloud at its foot
    let (mut pos, mut idx) = (Vec::<[f32; 3]>::new(), Vec::<u32>::new());
    for (part, across, up) in [(0.0, 96u32, 110u32), (1.0, 80, 26)] {
        let b = pos.len() as u32;
        for j in 0..=up { for i in 0..=across { pos.push([i as f32 / across as f32, j as f32 / up as f32, part]); } }
        for j in 0..up { for i in 0..across { let a = b + j * (across + 1) + i; idx.extend([a, a + 1, a + across + 2, a, a + across + 2, a + across + 1]); } }
    }
    let tube = meshes.add(Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_indices(Indices::U32(idx)));
    commands.spawn((Core, Mesh3d(tube), MeshMaterial3d(hearts.add(Heart { u: Look::default() })), Transform::default(), NoFrustumCulling, NotShadowCaster));
    let map = images.add(puffs());
    for i in 0..SLABS { commands.spawn((Slab(i), Mesh3d(mesh.clone()), MeshMaterial3d(mats.add(Puffs { u: Look::default(), map: map.clone() })), Transform::default(), NoFrustumCulling, NotShadowCaster)); }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(time: Res<Time>, w: Res<Weather>, sky: Res<Sky>, core: Single<(&MeshMaterial3d<Heart>, &mut Visibility), (With<Core>, Without<Slab>)>, mut hearts: ResMut<Assets<Heart>>, cam: Single<&Transform, (With<Camera3d>, Without<Slab>)>, mut slabs: Query<(&Slab, &mut Transform, &mut Visibility, &MeshMaterial3d<Puffs>)>, mut mats: ResMut<Assets<Puffs>>) {
    let (s, k) = (&w.storm, &w.storm.shape);
    let centre = Vec3::new(s.x as f32, 150.0, s.z as f32);
    let away = (centre - cam.translation).normalize_or(Vec3::Z);
    // the tip lags behind the cloud and wanders
    let (t, b) = (s.t as f32, k.bend as f32);
    let gnd = Vec2::new(s.x as f32 - (s.dir.sin() as f32) * b * 0.7 + (t * 0.19).sin() * b * 0.25, s.z as f32 - (s.dir.cos() as f32) * b * 0.7 + (t * 0.23).cos() * b * 0.25);
    let u = Look {
        gnd_top: Vec4::new(gnd.x, gnd.y, s.x as f32, s.z as f32), shape: Vec4::new(k.rg as f32, k.rt as f32, k.pw as f32, b), look: Vec4::new(k.turb as f32, k.deb as f32, k.deb_h as f32, 0.0),
        form: Vec4::from_array(s.form.map(|v| v as f32)), sun: sky.dir.extend(0.0), state: Vec4::new(s.touch as f32, s.power as f32, s.spin as f32, time.elapsed_secs()),
        light: sky.tint.extend(sky.nits), flash: sky.bolt.extend(sky.flash),
    };
    let (heart, mut shown) = core.into_inner();
    *shown = if s.form[3] > 0.3 && s.touch > 0.02 { Visibility::Inherited } else { Visibility::Hidden };
    if let Some(m) = hearts.get_mut(&heart.0) { m.into_inner().u = u; }
    for (slab, mut place, mut seen, mat) in &mut slabs {
        *seen = if s.form[3] > 0.3 { Visibility::Inherited } else { Visibility::Hidden };
        // only decides the drawing order: slice 3 is the farthest
        place.translation = centre + away * (slab.0 as f32 - 1.5);
        if let Some(m) = mats.get_mut(&mat.0) { m.into_inner().u = Look { sun: sky.dir.extend(slab.0 as f32), ..u }; }
    }
}
/// 2x2 sheet of wispy smoke: alpha = smoke, rg = bump direction.
fn puffs() -> Image {
    const S: usize = 256;
    const H: usize = S / 2;
    let mut r = Rng::new(99);
    let g: Vec<f32> = (0..32 * 32).map(|_| r.unit() as f32).collect();
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let n = |x: f32, y: f32| {
        let (xi, yi, u, v) = (x.floor() as i32, y.floor() as i32, ease(x - x.floor()), ease(y - y.floor()));
        let at = |i: i32, j: i32| g[(j.rem_euclid(32) * 32 + i.rem_euclid(32)) as usize];
        (at(xi, yi) * (1.0 - u) + at(xi + 1, yi) * u) * (1.0 - v) + (at(xi, yi + 1) * (1.0 - u) + at(xi + 1, yi + 1) * u) * v
    };
    let fb = |x: f32, y: f32| n(x, y) * 0.5 + n(x * 2.1 + 5.0, y * 2.1) * 0.27 + n(x * 4.3, y * 4.3 + 9.0) * 0.15 + n(x * 8.7 + 3.0, y * 8.7) * 0.08;
    let h: Vec<f32> = (0..S * S).map(|i| {
        let (x, y) = (i % S, i / S);
        let (u, v) = (((x % H) as f32 + 0.5) / H as f32 * 2.0 - 1.0, ((y % H) as f32 + 0.5) / H as f32 * 2.0 - 1.0);
        let k = (x / H) as f32 * 7.3 + (y / H) as f32 * 13.1;
        let rad = u.hypot(v) + (fb(u * 1.6 + k, v * 1.6 + k) - 0.5) * 0.85;
        (1.0 - rad).max(0.0).powf(1.15) * (0.35 + 1.25 * fb(u * 3.0 + k + 4.0, v * 3.0 + k)) * ((1.0 - u.abs().max(v.abs())) * 7.0).min(1.0)
    }).collect();
    let at = |x: i32, y: i32| h[y.clamp(0, S as i32 - 1) as usize * S + x.clamp(0, S as i32 - 1) as usize];
    let data = (0..S * S).flat_map(|i| {
        let (x, y) = ((i % S) as i32, (i / S) as i32);
        [128.0 + (at(x - 3, y) - at(x + 3, y)) * 420.0, 128.0 + (at(x, y - 3) - at(x, y + 3)) * 420.0, 255.0, h[i] * 290.0].map(|v| v.clamp(0.0, 255.0) as u8)
    }).collect();
    Image::new(Extent3d { width: S as u32, height: S as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD)
}
