//! Shows the storm: a supercell raymarched on the graphics card into a panorama, a few tiles per frame, and cross-faded on a dome around the camera.
use crate::{shot::Shot, sky::Sky, Focus};
use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor}, light::{NotShadowCaster, NotShadowReceiver}, mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey}, prelude::*,
    render::{
        extract_resource::{ExtractResource, ExtractResourcePlugin}, render_asset::RenderAssets,
        render_resource::{binding_types::{sampler, texture_3d, texture_storage_2d, uniform_buffer}, *},
        renderer::{RenderContext, RenderDevice, RenderGraph, RenderQueue}, texture::GpuImage, Render, RenderApp, RenderStartup, RenderSystems,
    },
    shader::ShaderRef,
};
use sim::storm::{Class, Rng, Storm};

const W: u32 = 2048;
const H: u32 = 768;
const TILE: u32 = 256;
/// Panorama size in tiles. MESO_SKY=3 draws the sky three times finer, for still pictures.
static GRID: std::sync::LazyLock<UVec2> = std::sync::LazyLock::new(|| UVec2::new(W / TILE, H / TILE) * std::env::var("MESO_SKY").ok().and_then(|v| v.parse().ok()).unwrap_or(1));

#[derive(Resource)]
pub struct Weather { pub storm: Storm }
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct Pano { images: [Handle<Image>; 2], pub noise: Handle<Image> }
#[derive(Clone, Copy, Default, ShaderType)]
struct Params { cam: Vec4, centre: Vec4, sun: Vec4, form: Vec4, kind: Vec4, rain: Vec4, tile: UVec4, extra: Vec4 }
/// The tiles to draw this frame, and into which of the two panoramas.
#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(RenderApp)]
struct Job { params: Vec<Params>, into: usize }

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Dome {
    /// x: blend from the first panorama to the second, y: brightness in nits.
    #[uniform(0)]
    look: Vec4,
    #[texture(1)]
    #[sampler(2)]
    a: Handle<Image>,
    #[texture(3)]
    b: Handle<Image>,
    #[uniform(4)]
    light: DomeLight,
}
/// Color of the light on the clouds; where the lightning is and how bright; the light's direction and how dark it is.
#[derive(Clone, Copy, Debug, Default, ShaderType)]
struct DomeLight { tint: Vec4, flash: Vec4, sun: Vec4 }
impl Material for Dome {
    fn vertex_shader() -> ShaderRef { "shaders/dome.wesl".into() }
    fn fragment_shader() -> ShaderRef { "shaders/dome.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Premultiplied }
    fn enable_prepass() -> bool { false }
    fn enable_shadows() -> bool { false }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        Ok(())
    }
}

pub fn plugin(app: &mut App) {
    app.add_plugins((MaterialPlugin::<Dome>::default(), ExtractResourcePlugin::<Pano>::default(), ExtractResourcePlugin::<Job>::default()))
        .init_resource::<Job>()
        .add_systems(Startup, setup)
        .add_systems(Update, (advance, plan).chain());
    app.sub_app_mut(RenderApp).add_systems(RenderStartup, pipeline).add_systems(Render, bind.in_set(RenderSystems::PrepareBindGroups)).add_systems(RenderGraph, march.before(bevy::core_pipeline::schedule::camera_driver));
}
pub fn setup(mut commands: Commands, shot: Res<Shot>, mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<Dome>>) {
    let mut im = Image::new_target_texture(GRID.x * TILE, GRID.y * TILE, TextureFormat::Rgba16Float, None);
    im.asset_usage = RenderAssetUsages::RENDER_WORLD;
    im.texture_descriptor.usage = TextureUsages::COPY_DST | TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    im.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, ..default() });
    let pano = Pano { images: [images.add(im.clone()), images.add(im)], noise: images.add(noise()) };
    commands.spawn((Mesh3d(meshes.add(Sphere::new(1.0).mesh().uv(96, 48))), MeshMaterial3d(mats.add(Dome { look: Vec4::new(0.0, 9000.0, 0.0, 0.0), a: pano.images[0].clone(), b: pano.images[1].clone(), light: DomeLight::default() })), Transform::from_scale(Vec3::splat(8000.0)), NoFrustumCulling, NotShadowCaster, NotShadowReceiver));
    commands.insert_resource(pano);
    let mut storm = Storm::new(shot.tornado, shot.class, shot.seed);
    // starts to the north-east and tracks across the player's road
    (storm.x, storm.z, storm.dir, storm.v) = (shot.at[0], shot.at[1], 2.6, 5.0);
    if shot.mature { storm.mature(); }
    commands.insert_resource(Weather { storm });
}
fn advance(time: Res<Time>, mut w: ResMut<Weather>) {
    w.storm.step(time.delta_secs_f64());
}
/// Splits one panorama over many frames; when it is complete the dome fades to it and the next one starts.
fn plan(ready: Option<Res<crate::ground::GroundReady>>, time: Res<Time>, w: Res<Weather>, focus: Res<Focus>, sky: Res<Sky>, shot: Res<Shot>, cam: Single<&Transform, With<Camera3d>>, mut job: ResMut<Job>, mut mats: ResMut<Assets<Dome>>, mut state: Local<(u32, f32, Vec<Params>, u32)>) {
    let s = &w.storm;
    let (next, fade, frozen, rounds) = &mut *state;
    let tiles = GRID.x * GRID.y;
    // a still picture needs only one sky, drawn once everything it uses has loaded
    if shot.path.is_some() && (ready.is_none() || (*rounds >= 2 && !shot.video())) { job.params.clear(); return; }
    if *next == 0 {
        let (kind, rain) = match s.class {
            Class::Classic => (Vec4::new(1.06, 330.0, 1.0, 0.0), Vec4::new(1450.0, -1250.0, 1300.0, 2.6)),
            Class::LowPrecip => (Vec4::new(0.60, 620.0, 1.9, 0.15), Vec4::new(1500.0, -1300.0, 800.0, 0.5)),
            Class::HighPrecip => (Vec4::new(1.25, 300.0, 0.7, 1.0), Vec4::new(700.0, -1200.0, 1420.0, 6.0)),
        };
        // the whole panorama uses one moment and one place, so its tiles line up
        let base = Params {
            cam: focus.0.with_y(cam.translation.y).extend(s.t as f32), centre: Vec4::new(s.x as f32, 0.0, s.z as f32, s.spin as f32), sun: sky.dir.extend(0.37),
            form: Vec4::from_array(s.form.map(|v| v as f32)), kind, rain, tile: UVec4::new(0, 0, 130, 0), extra: Vec4::new(s.shape.rt as f32, 0.0, 0.0, 0.0),
        };
        *frozen = (0..tiles).map(|i| Params { tile: UVec4::new(i % GRID.x * TILE, i / GRID.x * TILE, 130, 0), ..base }).collect();
    }
    // the first one is drawn at once, so the sky is never empty
    let n = if *rounds == 0 || (shot.path.is_some() && !shot.video()) { tiles } else { 1 };
    job.params = frozen[*next as usize..(*next + n).min(tiles) as usize].to_vec();
    job.into = (*rounds % 2) as usize;
    *next += n;
    if *next >= tiles { *next = 0; *rounds += 1; }
    let target = if *rounds == 0 { 0.0 } else { ((*rounds - 1) % 2) as f32 };
    *fade += (target - *fade).clamp(-time.delta_secs() * 2.5, time.delta_secs() * 2.5);
    if *rounds <= 1 || (shot.path.is_some() && !shot.video()) { *fade = target; }
    for (_, m) in mats.iter_mut() {
        m.look = Vec4::new(*fade, sky.nits, time.elapsed_secs(), 0.0);
        m.light = DomeLight { tint: sky.tint.extend(0.0), flash: sky.bolt.extend(sky.flash), sun: sky.dir.extend(sky.night) };
    }
}
/// Tiling 3D noise: r = smooth billows, g = cauliflower lumps.
fn noise() -> Image {
    const N: usize = 64;
    let mut r = Rng::new(1337);
    let (mut smooth, mut lumps) = (vec![0f32; N * N * N], vec![0f32; N * N * N]);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    for (c, amp) in [(4usize, 0.5f32), (8, 0.27), (16, 0.15), (32, 0.08)] {
        let g: Vec<f32> = (0..c * c * c).map(|_| r.unit() as f32).collect();
        let at = |x: usize, y: usize, z: usize| g[(z % c) * c * c + (y % c) * c + x % c];
        for (i, v) in smooth.iter_mut().enumerate() {
            let p = [i % N, i / N % N, i / N / N].map(|v| v as f32 * c as f32 / N as f32);
            let ([x, y, z], [u, v2, w]) = (p.map(|v| v as usize), p.map(|v| ease(v.fract())));
            let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
            let row = |y, z| mix(at(x, y, z), at(x + 1, y, z), u);
            *v += amp * mix(mix(row(y, z), row(y + 1, z), v2), mix(row(y, z + 1), row(y + 1, z + 1), v2), w);
        }
    }
    for (c, amp) in [(4i32, 0.62f32), (8, 0.38)] {
        let g: Vec<Vec3> = (0..c * c * c).map(|_| Vec3::new(r.unit() as f32, r.unit() as f32, r.unit() as f32)).collect();
        for (i, v) in lumps.iter_mut().enumerate() {
            let p = Vec3::new((i % N) as f32, (i / N % N) as f32, (i / N / N) as f32) * c as f32 / N as f32;
            let cell = p.floor().as_ivec3();
            let mut near = 9f32;
            for k in -1..2 { for j in -1..2 { for l in -1..2 {
                let q = cell + IVec3::new(l, j, k);
                let m = q.rem_euclid(IVec3::splat(c));
                near = near.min((q.as_vec3() + g[(m.z * c * c + m.y * c + m.x) as usize]).distance_squared(p));
            } } }
            *v += amp * (1.0 - near.sqrt()).max(0.0);
        }
    }
    let mean = lumps.iter().sum::<f32>() / lumps.len() as f32;
    let dev = (lumps.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / lumps.len() as f32).sqrt();
    let data = smooth.iter().zip(&lumps).flat_map(|(a, b)| [(a - 0.5) * 1.7 + 0.5, (b - mean) / dev * 0.21 + 0.5]).map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8).collect();
    let mut im = Image::new(Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: N as u32 }, TextureDimension::D3, data, TextureFormat::Rg8Unorm, RenderAssetUsages::RENDER_WORLD);
    im.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, address_mode_w: ImageAddressMode::Repeat, mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, ..default() });
    im
}

#[derive(Resource)]
struct Pipe { layout: BindGroupLayoutDescriptor, id: CachedComputePipelineId }
#[derive(Resource)]
struct Binds(Vec<BindGroup>);
fn pipeline(mut commands: Commands, server: Res<AssetServer>, cache: Res<PipelineCache>) {
    let layout = BindGroupLayoutDescriptor::new("storm", &BindGroupLayoutEntries::sequential(ShaderStages::COMPUTE, (
        uniform_buffer::<Params>(false), texture_3d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering), texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
    )));
    let id = cache.queue_compute_pipeline(ComputePipelineDescriptor { layout: vec![layout.clone()], shader: server.load("shaders/storm.wesl"), entry_point: Some("main".into()), ..default() });
    commands.insert_resource(Pipe { layout, id });
}
fn bind(mut commands: Commands, pipe: Res<Pipe>, images: Res<RenderAssets<GpuImage>>, pano: Option<Res<Pano>>, job: Option<Res<Job>>, device: Res<RenderDevice>, cache: Res<PipelineCache>, queue: Res<RenderQueue>) {
    let (Some(pano), Some(job)) = (pano, job) else { return };
    let (Some(out), Some(noise)) = (images.get(&pano.images[job.into]), images.get(&pano.noise)) else { return };
    let groups = job.params.iter().map(|p| {
        let mut buf = UniformBuffer::from(*p);
        buf.write_buffer(&device, &queue);
        device.create_bind_group("storm", &cache.get_bind_group_layout(&pipe.layout), &BindGroupEntries::sequential((&buf, &noise.texture_view, &noise.sampler, &out.texture_view)))
    }).collect();
    commands.insert_resource(Binds(groups));
}
fn march(mut ctx: RenderContext, binds: Option<Res<Binds>>, cache: Res<PipelineCache>, pipe: Res<Pipe>) {
    let (Some(binds), Some(p)) = (binds, cache.get_compute_pipeline(pipe.id)) else { return };
    let mut pass = ctx.command_encoder().begin_compute_pass(&ComputePassDescriptor::default());
    pass.set_pipeline(p);
    for g in &binds.0 { pass.set_bind_group(0, g, &[]); pass.dispatch_workgroups(TILE / 8, TILE / 8, 1); }
}
