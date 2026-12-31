//! The wind effect on the screen itself: streaks that build with the wind and cover everything inside the tornado.
use crate::{funnel::Inside, sky::Sky, storm::Weather};
use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Gust {
    #[uniform(0)]
    u: Vec4,
}
impl UiMaterial for Gust { fn fragment_shader() -> ShaderRef { "shaders/gust.wesl".into() } }

pub fn plugin(app: &mut App) { app.add_plugins(UiMaterialPlugin::<Gust>::default()).add_systems(Startup, setup).add_systems(Update, blow.run_if(resource_exists::<Weather>)); }
fn setup(mut commands: Commands, mut mats: ResMut<Assets<Gust>>) {
    // under the gauges, over the world
    commands.spawn((MaterialNode(mats.add(Gust { u: Vec4::ZERO })), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, GlobalZIndex(-10), Pickable::IGNORE, Visibility::Hidden));
}
fn blow(time: Res<Time>, w: Res<Weather>, inside: Res<Inside>, sky: Res<Sky>, cam: Single<&Transform, With<Camera3d>>, mut node: Single<(&MaterialNode<Gust>, &mut Visibility)>, mut mats: ResMut<Assets<Gust>>) {
    let p = cam.translation;
    let mph = w.storm.wind(p.x as f64, p.z as f64, time.elapsed_secs_f64()).length() as f32 * 2.237;
    let k = (((mph - 75.0) / 110.0).clamp(0.0, 0.75) * (1.0 - (p.y - 60.0).clamp(0.0, 100.0) / 100.0)).max(inside.0);
    *node.1 = if k > 0.01 { Visibility::Inherited } else { Visibility::Hidden };
    if k > 0.01 && let Some(m) = mats.get_mut(&node.0.0) { m.into_inner().u = Vec4::new(time.elapsed_secs() % 600.0, k, 1.0 - 0.72 * sky.night + sky.flash * 0.8, inside.0); }
}
