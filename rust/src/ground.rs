//! Terrain tiles around the player. Roads, shoulders, grass and mud are painted per pixel from photo textures.
use crate::Focus;
use bevy::{
    asset::RenderAssetUsages, image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor}, mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension}, platform::collections::HashMap, prelude::*, render::render_resource::*, shader::ShaderRef,
};
use sim::terrain;

pub type GroundMat = ExtendedMaterial<StandardMaterial, Ground>;
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Ground {
    /// x: how wet the ground is, 0 to 1. y: 0 for the ground itself, else which pavement (see paving.rs).
    #[uniform(100)]
    pub look: Vec4,
    /// Color photos with roughness in alpha: grass, asphalt, mud, gravel, concrete.
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    pub color: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    pub normal: Handle<Image>,
    /// What each street plan covers: no grass, lawn, gravel, levelled. One more layer says which plan each map cell uses:
    /// browsers allow only 16 textures per surface, and this surface needs every one.
    #[texture(104, dimension = "2d_array")]
    pub plans: Handle<Image>,
}
/// The street plans as textures, shared by the ground and the grass.
#[derive(Resource, Clone)]
pub struct Plans { pub plans: Handle<Image>, pub kinds: Handle<Image> }
impl FromWorld for Plans {
    fn from_world(world: &mut World) -> Self {
        use sim::plan::{ALL, KINDS, MAP_W, N, PLANS};
        let mut images = world.resource_mut::<Assets<Image>>();
        let mut data: Vec<u8> = ALL.iter().flat_map(|p| p.mask.iter().flatten().copied()).collect();
        const W: usize = MAP_W as usize;
        const { assert!(W <= N) };
        let at = data.len();
        data.resize(at + N * N * 4, 0);
        for (i, k) in KINDS.iter().enumerate() { data[at + (i / W * N + i % W) * 4] = *k; }
        let mut plans = Image::new(Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: PLANS as u32 + 1 }, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
        plans.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
        plans.sampler = ImageSampler::linear();
        let kinds = Image::new(Extent3d { width: MAP_W as u32, height: MAP_W as u32, depth_or_array_layers: 1 }, TextureDimension::D2, KINDS.clone(), TextureFormat::R8Uint, RenderAssetUsages::RENDER_WORLD);
        Plans { plans: images.add(plans), kinds: images.add(kinds) }
    }
}
impl MaterialExtension for Ground {
    fn fragment_shader() -> ShaderRef { "shaders/ground.wesl".into() }
}
pub const LAYERS: usize = 5;
const TILE: f64 = 100.0;
const REACH: i32 = 14;

#[derive(Resource)]
struct Photos { images: Vec<Handle<Image>> }
#[derive(Resource)]
pub struct GroundReady(pub Handle<GroundMat>);
#[derive(Resource, Default)]
struct Tiles(HashMap<(i32, i32), (Entity, i32)>);
#[derive(Component)]
struct Horizon;

pub fn plugin(app: &mut App) {
    app.init_resource::<Tiles>().init_resource::<Plans>().add_systems(Startup, load).add_systems(Update, (stack.run_if(not(resource_exists::<GroundReady>)), (tiles, horizon).run_if(resource_exists::<GroundReady>)));
}
fn load(mut commands: Commands, server: Res<AssetServer>) {
    let images = (0..LAYERS).flat_map(|i| ["d", "n", "r"].map(|k| server.load(format!("ground/{i}_{k}.jpg")))).collect();
    commands.insert_resource(Photos { images });
}
/// Joins photos (color, normal, roughness of each layer) into two layered textures with mipmaps, once they have all loaded.
pub fn layered(photos: &[Handle<Image>], images: &mut Assets<Image>) -> Option<(Handle<Image>, Handle<Image>)> {
    let all = photos.iter().map(|h| images.get(h).and_then(|i| i.clone().try_into_dynamic().ok()).map(|d| d.to_rgba8())).collect::<Option<Vec<_>>>()?;
    let (n, layers) = (all[0].width(), all.len() / 3);
    let (mut color, mut normal) = (Vec::new(), Vec::new());
    for l in 0..layers {
        let (mut c, r) = (all[l * 3].clone(), &all[l * 3 + 2]);
        for (p, q) in c.pixels_mut().zip(r.pixels()) { p.0[3] = q.0[0]; }
        mips(c.into_raw(), n as usize, true, &mut color);
        mips(all[l * 3 + 1].clone().into_raw(), n as usize, false, &mut normal);
    }
    let mut build = |data: Vec<u8>, format| {
        let mut im = Image::new_uninit(Extent3d { width: n, height: n, depth_or_array_layers: layers as u32 }, TextureDimension::D2, format, RenderAssetUsages::RENDER_WORLD);
        im.data = Some(data);
        im.texture_descriptor.mip_level_count = n.ilog2() + 1;
        im.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
        im.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, anisotropy_clamp: 8, ..default() });
        images.add(im)
    };
    let color = build(color, TextureFormat::Rgba8UnormSrgb);
    Some((color, build(normal, TextureFormat::Rgba8Unorm)))
}
fn stack(mut commands: Commands, photos: Res<Photos>, plans: Res<Plans>, mut images: ResMut<Assets<Image>>, mut mats: ResMut<Assets<GroundMat>>) {
    let Some((color, normal)) = layered(&photos.images, &mut images) else { return };
    let extension = Ground { look: Vec4::new(std::env::var("MESO_WET").ok().and_then(|v| v.parse().ok()).unwrap_or(0.25), 0.0, 0.0, 0.0), color, normal, plans: plans.plans.clone() };
    commands.insert_resource(GroundReady(mats.add(ExtendedMaterial { base: StandardMaterial { perceptual_roughness: 0.95, reflectance: 0.35, ..default() }, extension })));
}
/// Appends an image and all its smaller versions. Color is averaged in linear light so distant ground keeps its brightness.
pub fn mips(mut px: Vec<u8>, mut n: usize, srgb: bool, out: &mut Vec<u8>) {
    let lin: Vec<f32> = (0..256).map(|v| (v as f32 / 255.0).powf(2.2)).collect();
    loop {
        out.extend_from_slice(&px);
        if n == 1 { return; }
        let h = n / 2;
        let mut next = vec![0u8; h * h * 4];
        for y in 0..h {
            for x in 0..h {
                for c in 0..4 {
                    let at = |dx: usize, dy: usize| px[((y * 2 + dy) * n + x * 2 + dx) * 4 + c];
                    let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                    next[(y * h + x) * 4 + c] = if srgb && c < 3 { ((four.iter().map(|&v| lin[v as usize]).sum::<f32>() / 4.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8 } else { (four.iter().map(|&v| v as u32).sum::<u32>() / 4) as u8 };
                }
            }
        }
        (px, n) = (next, h);
    }
}
fn tiles(mut commands: Commands, focus: Res<Focus>, mat: Res<GroundReady>, mut tiles: ResMut<Tiles>, mut meshes: ResMut<Assets<Mesh>>) {
    let c = ((focus.0.x as f64 / TILE).round() as i32, (focus.0.z as f64 / TILE).round() as i32);
    tiles.0.retain(|k, (e, _)| { let keep = (k.0 - c.0).abs() <= REACH + 1 && (k.1 - c.1).abs() <= REACH + 1; if !keep { commands.entity(*e).despawn(); } keep });
    let mut budget = if tiles.0.is_empty() { 10_000 } else { 6 };
    for i in c.0 - REACH..=c.0 + REACH {
        for j in c.1 - REACH..=c.1 + REACH {
            let far = (i - c.0).abs().max((j - c.1).abs());
            let cells = match far { 0..=1 => 50, 2..=4 => 25, _ => 10 };
            if budget == 0 { return; }
            if let Some(&(e, have)) = tiles.0.get(&(i, j)) { if have >= cells { continue; } commands.entity(e).despawn(); }
            budget -= 1;
            let (x, z) = (i as f64 * TILE, j as f64 * TILE);
            let e = commands.spawn((Mesh3d(meshes.add(tile(x, z, cells))), MeshMaterial3d(mat.0.clone()), Transform::from_xyz(x as f32, 0.0, z as f32))).id();
            tiles.0.insert((i, j), (e, cells));
        }
    }
}
/// Coarse land from the edge of the tiles to the horizon.
fn horizon(mut commands: Commands, focus: Res<Focus>, mat: Res<GroundReady>, mut meshes: ResMut<Assets<Mesh>>, old: Query<Entity, With<Horizon>>, mut last: Local<Option<(i32, i32)>>) {
    let c = ((focus.0.x as f64 / TILE).round() as i32, (focus.0.z as f64 / TILE).round() as i32);
    if last.is_some_and(|l| l == c) { return; }
    *last = Some(c);
    for e in &old { commands.entity(e).despawn(); }
    let (x0, z0) = (c.0 as f64 * TILE, c.1 as f64 * TILE);
    let (mut pos, mut nor, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    const A: u32 = 160;
    const R: u32 = 48;
    let inner = REACH as f64 * TILE - 60.0;
    for j in 0..=R {
        let t = j as f64 / R as f64;
        let e = inner * (34.0f64).powf(t * t * 0.35 + t * 0.65);
        for i in 0..A {
            // square near the tiles, round far away
            let a = i as f64 / A as f64 * std::f64::consts::TAU;
            let (s, k) = a.sin_cos();
            let q = e * (1.0 / s.abs().max(k.abs()) * (1.0 - t) + t);
            let (x, z) = (k * q, s * q);
            pos.push([x as f32, (terrain::height(x0 + x, z0 + z) - if j == 0 { 6.0 } else { 1.0 }) as f32, z as f32]);
            nor.push([0.0, 1.0, 0.0]);
            if j < R { let n = (i + 1) % A; let (a, b) = (j * A + i, j * A + n); idx.extend([a, b, a + A, b, b + A, a + A]); }
        }
    }
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor).with_inserted_indices(Indices::U32(idx));
    commands.spawn((Horizon, Mesh3d(meshes.add(mesh)), MeshMaterial3d(mat.0.clone()), Transform::from_xyz(x0 as f32, 0.0, z0 as f32), bevy::light::NotShadowCaster));
}
fn tile(x0: f64, z0: f64, n: i32) -> Mesh {
    let (mut pos, mut nor, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    // one extra ring, pulled down, hides seams between tiles of different detail
    for j in -1..=n + 1 {
        for i in -1..=n + 1 {
            let (x, z) = ((i.clamp(0, n) as f64 / n as f64 - 0.5) * TILE, (j.clamp(0, n) as f64 / n as f64 - 0.5) * TILE);
            let skirt = i < 0 || j < 0 || i > n || j > n;
            pos.push([x as f32, (terrain::height(x0 + x, z0 + z) - if skirt { 1.5 } else { 0.0 }) as f32, z as f32]);
            nor.push(terrain::normal(x0 + x, z0 + z).as_vec3().to_array());
        }
    }
    let w = (n + 3) as u32;
    for j in 0..w - 1 { for i in 0..w - 1 { let a = j * w + i; idx.extend([a, a + w, a + 1, a + 1, a + w, a + w + 1]); } }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor).with_inserted_indices(Indices::U32(idx))
}
