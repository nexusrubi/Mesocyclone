//! Real grass blades near the camera. Each patch is one shared mesh; the shader sets it on the ground and bends it in the wind.
use crate::Focus;
use bevy::{asset::RenderAssetUsages, light::NotShadowCaster, mesh::{Indices, PrimitiveTopology}, pbr::{ExtendedMaterial, MaterialExtension}, camera::visibility::NoFrustumCulling, prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};
use sim::storm::Rng;

pub type GrassMat = ExtendedMaterial<StandardMaterial, Grass>;
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Grass {
    /// xy: wind in m/s, z: how far grass is drawn.
    #[uniform(100)]
    pub wind: Vec4,
    #[texture(101, dimension = "2d_array", visibility(vertex, fragment))]
    #[sampler(102, visibility(vertex, fragment))]
    pub plans: Handle<Image>,
    #[texture(103, sample_type = "u_int", visibility(vertex, fragment))]
    pub kinds: Handle<Image>,
}
impl MaterialExtension for Grass {
    fn vertex_shader() -> ShaderRef { "shaders/grass.wesl".into() }
    fn fragment_shader() -> ShaderRef { "shaders/grass.wesl".into() }
    fn enable_prepass() -> bool { false }
    fn enable_shadows() -> bool { false }
}
const PATCH: f32 = 4.0;
/// Rings of detail: outer distance, blades per patch, blade width.
const RINGS: [(f32, usize, f32); 3] = [(14.0, 1500, 0.010), (34.0, 520, 0.020), (80.0, 150, 0.045)];

#[derive(Component)]
struct Patch;
#[derive(Resource)]
struct Kit { meshes: Vec<[Handle<Mesh>; 2]>, mat: Handle<GrassMat>, at: Option<IVec2> }

pub fn plugin(app: &mut App) { app.add_systems(Startup, setup).add_systems(Update, follow); }
fn setup(mut commands: Commands, plans: Res<crate::ground::Plans>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<GrassMat>>) {
    let meshes = RINGS.iter().enumerate().map(|(r, &(_, n, w))| [0, 1].map(|v| meshes.add(patch(n, w, r, (r * 2 + v) as u64)))).collect();
    let mat = mats.add(ExtendedMaterial { base: StandardMaterial { double_sided: true, cull_mode: None, perceptual_roughness: 0.62, reflectance: 0.25, ..default() }, extension: Grass { wind: Vec4::new(6.0, 2.0, RINGS[2].0, 0.0), plans: plans.plans.clone(), kinds: plans.kinds.clone() } });
    commands.insert_resource(Kit { meshes, mat, at: None });
}
fn patch(blades: usize, width: f32, ring: usize, seed: u64) -> Mesh {
    let mut r = Rng::new(seed + 40);
    let mut u = move || r.unit() as f32;
    let (mut pos, mut nor, mut uv, mut idx) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let segs = if ring == 0 { 3 } else { 2 };
    for _ in 0..blades {
        // blades grow in tufts
        let (tx, tz) = ((u() * 14.0).floor() + u() * u() * 0.7, (u() * 14.0).floor() + u() * u() * 0.7);
        let (x, z) = ((tx / 14.0 - 0.5) * PATCH, (tz / 14.0 - 0.5) * PATCH);
        let (a, h, lean, tint) = (u() * 6.2832, 0.16 + 0.34 * u() * u() + 0.05 * u(), 0.15 + 0.55 * u(), u());
        let (dir, side) = (Vec3::new(a.cos(), 0.0, a.sin()), Vec3::new(-a.sin(), 0.0, a.cos()));
        let base = pos.len() as u32;
        for k in 0..=segs {
            let t = k as f32 / segs as f32;
            let c = Vec3::new(x, 0.0, z) + Vec3::Y * h * t * (1.0 - 0.25 * lean * t) + dir * h * lean * t * t;
            let n = (dir * -0.6 + Vec3::Y * 0.9).normalize();
            let w = width * (0.6 + 0.8 * tint) * (1.0 - t * t);
            for s in if k == segs { &[0.0][..] } else { &[-1.0, 1.0][..] } {
                pos.push((c + side * w * *s).to_array());
                nor.push((n + side * *s * 0.35).normalize().to_array());
                uv.push([tint, t]);
            }
        }
        for k in 0..segs as u32 - 1 { let b = base + k * 2; idx.extend([b, b + 1, b + 2, b + 1, b + 3, b + 2]); }
        let b = base + (segs as u32 - 1) * 2;
        idx.extend([b, b + 1, b + 2]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(idx))
}
fn follow(mut commands: Commands, focus: Res<Focus>, mut kit: ResMut<Kit>, old: Query<Entity, With<Patch>>) {
    let c = (focus.0.xz() / PATCH).round().as_ivec2();
    if kit.at == Some(c) { return; }
    kit.at = Some(c);
    for e in &old { commands.entity(e).despawn(); }
    let n = (RINGS[2].0 / PATCH) as i32 + 1;
    for i in -n..=n {
        for j in -n..=n {
            let r = Vec2::new(i as f32, j as f32).length() * PATCH;
            let Some(ring) = RINGS.iter().position(|k| r < k.0) else { continue };
            let k = c + IVec2::new(i, j);
            let at = k.as_vec2() * PATCH;
            if sim::terrain::road_dist(at.x as f64, at.y as f64) < 3.0 || [(0, 0), (-1, -1), (1, -1), (-1, 1), (1, 1)].iter().all(|&(a, b)| sim::plan::pave(at.x as f64 + a as f64 * 1.8, at.y as f64 + b as f64 * 1.8).0) { continue; }
            let h = (k.x.wrapping_mul(73856093) ^ k.y.wrapping_mul(19349663)).unsigned_abs();
            commands.spawn((Patch, Mesh3d(kit.meshes[ring][(h & 1) as usize].clone()), MeshMaterial3d(kit.mat.clone()), Transform::from_xyz(at.x, 0.0, at.y).with_rotation(Quat::from_rotation_y((h >> 1 & 3) as f32 * std::f32::consts::FRAC_PI_2)), NotShadowCaster, NoFrustumCulling));
        }
    }
}
