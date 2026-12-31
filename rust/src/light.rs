//! Sun, physical sky, haze and the camera's lens.
use bevy::{
    anti_alias::taa::TemporalAntiAliasing, camera::{Exposure, Hdr}, core_pipeline::tonemapping::Tonemapping,
    light::{atmosphere::ScatteringMedium, light_consts::lux, Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder, DirectionalLightShadowMap, SunDisk},
    pbr::{AtmosphereSettings, ContactShadows, ScreenSpaceAmbientOcclusion}, post_process::bloom::Bloom, prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
};

pub fn plugin(app: &mut App) {
    app.insert_resource(ClearColor(Color::BLACK))
        .insert_resource(GlobalAmbientLight::NONE)
        .insert_resource(DirectionalLightShadowMap { size: if crate::LIGHT { 2048 } else { 4096 } })
        .add_systems(Startup, setup);
}
fn setup(mut commands: Commands, mut media: ResMut<Assets<ScatteringMedium>>) {
    if !std::env::var("MESO_OFF").unwrap_or_default().contains("sky") { commands.spawn(Atmosphere::earth(media.add(ScatteringMedium::earth(256, 256)))); }
    commands.spawn((
        DirectionalLight { shadow_maps_enabled: true, contact_shadows_enabled: !crate::LIGHT, illuminance: lux::RAW_SUNLIGHT, ..default() },
        // the clock in sky.rs moves it
        Transform::default(),
        crate::sky::Sunlight,
        SunDisk::EARTH,
        CascadeShadowConfigBuilder { num_cascades: std::env::var("MESO_SHADE").ok().and_then(|v| v.parse().ok()).unwrap_or(if crate::LIGHT { 2 } else { 4 }), first_cascade_far_bound: 12.0, maximum_distance: if crate::LIGHT { 140.0 } else { 260.0 }, ..default() }.build(),
    ));
    let off = std::env::var("MESO_OFF").unwrap_or_default();
    let mut cam = commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection { fov: 0.95, near: 0.1, far: 60000.0, ..default() }),
        Transform::from_xyz(5.0, 2.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
        Hdr,
        Exposure { ev100: 13.35 },
        (Tonemapping::AgX, Msaa::Off),
        ColorGrading { global: ColorGradingGlobal { temperature: 0.0, post_saturation: 1.0, ..default() }, shadows: ColorGradingSection { contrast: 1.06, ..default() }, midtones: ColorGradingSection { contrast: 1.10, ..default() }, highlights: ColorGradingSection { contrast: 1.04, ..default() } },
        SpatialListener::new(0.3),
    ));
    if !off.contains("sky") { cam.insert((AtmosphereSettings::default(), AtmosphereEnvironmentMapLight { intensity: 0.75, ..default() })); }
    if !off.contains("bloom") { cam.insert(Bloom { intensity: 0.12, ..Bloom::NATURAL }); }
    if !off.contains("taa") { cam.insert(TemporalAntiAliasing::default()); }
    if !crate::LIGHT && !off.contains("ssao") { cam.insert((ScreenSpaceAmbientOcclusion::default(), ContactShadows::default())); }
}
