//! The tornado: one dense, turning cloud drawn by funnel.wesl inside a box that follows the storm.
use crate::{sky::Sky, storm::{Pano, Weather}};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, mesh::MeshVertexBufferLayoutRef, pbr::{MaterialPipeline, MaterialPipelineKey}, prelude::*, render::render_resource::*, shader::ShaderRef};

#[derive(Clone, Copy, Debug, Default, ShaderType)]
struct Look { gnd_top: Vec4, shape: Vec4, form: Vec4, sun: Vec4, state: Vec4, light: Vec4, flash: Vec4 }
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Funnel {
    #[uniform(0)]
    u: Look,
    #[texture(1, dimension = "3d")]
    #[sampler(2)]
    noise: Handle<Image>,
}
impl Material for Funnel {
    fn vertex_shader() -> ShaderRef { "shaders/funnel.wesl".into() }
    fn fragment_shader() -> ShaderRef { "shaders/funnel.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Premultiplied }
    fn enable_prepass() -> bool { false }
    fn enable_shadows() -> bool { false }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        // only the far sides of the box, so it also works from inside
        d.primitive.cull_mode = Some(Face::Front);
        d.vertex.buffers = vec![layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?];
        Ok(())
    }
}
#[derive(Component)]
struct Body;
/// How far the camera is inside the tornado, 0 to 1.
#[derive(Resource, Default)]
pub struct Inside(pub f32);

pub fn plugin(app: &mut App) { app.init_resource::<Inside>().add_plugins(MaterialPlugin::<Funnel>::default()).add_systems(Startup, setup.after(crate::storm::setup)).add_systems(Update, update); }
fn setup(mut commands: Commands, pano: Res<Pano>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<Funnel>>) {
    commands.spawn((Body, Mesh3d(meshes.add(Cuboid::from_length(1.0))), MeshMaterial3d(mats.add(Funnel { u: Look::default(), noise: pano.noise.clone() })), Transform::default(), NoFrustumCulling, NotShadowCaster));
}
fn update(time: Res<Time>, mut inside: ResMut<Inside>, cam: Single<&Transform, (With<Camera3d>, Without<Body>)>, w: Res<Weather>, sky: Res<Sky>, body: Single<(&MeshMaterial3d<Funnel>, &mut Transform, &mut Visibility), With<Body>>, mut mats: ResMut<Assets<Funnel>>) {
    let (s, k) = (&w.storm, &w.storm.shape);
    // the tip lags behind the cloud and wanders
    let (t, b) = (s.t as f32, k.bend as f32);
    let gnd = Vec2::new(s.x as f32 - (s.dir.sin() as f32) * b * 0.7 + (t * 0.19).sin() * b * 0.25, s.z as f32 - (s.dir.cos() as f32) * b * 0.7 + (t * 0.23).cos() * b * 0.25);
    // the axis bends towards the cloud higher up
    let up = (cam.translation.y / 415.0).clamp(0.0, 1.0);
    let mid = gnd.lerp(Vec2::new(s.x as f32, s.z as f32), up * up * (3.0 - 2.0 * up));
    let wide = (k.rg + (k.rt - k.rg) * (up as f64).powf(k.pw)).max(k.core * 1.05) as f32;
    let x = ((wide * 1.08 - cam.translation.xz().distance(mid)) / (wide * 0.3)).clamp(0.0, 1.0);
    inside.0 = x * x * (3.0 - 2.0 * x) * s.power as f32 * (1.0 - ((cam.translation.y - 300.0) / 80.0).clamp(0.0, 1.0));
    let (mat, mut place, mut seen) = body.into_inner();
    *seen = if s.form[3] > 0.3 && s.touch > 0.02 && inside.0 < 0.95 { Visibility::Inherited } else { Visibility::Hidden };
    place.translation = Vec3::new(s.x as f32, 150.0, s.z as f32);
    if let Some(m) = mats.get_mut(&mat.0) {
        m.into_inner().u = Look {
            gnd_top: Vec4::new(gnd.x, gnd.y, s.x as f32, s.z as f32), shape: Vec4::new(k.rg as f32, k.rt as f32, k.pw as f32, b), form: Vec4::new(k.turb as f32, inside.0, 0.0, 0.0),
            sun: sky.dir.extend(0.0), state: Vec4::new(s.touch as f32, s.power as f32, s.spin as f32, time.elapsed_secs()), light: sky.tint.extend(sky.nits), flash: sky.bolt.extend(sky.flash),
        };
    }
}
