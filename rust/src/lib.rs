//! Mesocyclone: a tornado chasing game. Rules live in the `sim` crate, everything you see and hear lives here.
use bevy::{pbr::ExtendedMaterial, prelude::*};

mod build;
mod cars;
mod funnel;
mod grass;
mod ground;
mod gust;
mod light;
pub mod models;
mod paving;
mod shot;
mod sky;
mod sound;
mod storm;
mod town;
#[cfg(target_arch = "wasm32")]
mod web;
mod wreck;

/// Phones and browsers draw a lighter version of the same world.
pub const LIGHT: bool = cfg!(any(target_os = "android", target_os = "ios", target_arch = "wasm32"));
/// Where the camera is centred: the vehicle (or later the player on foot).
#[derive(Resource, Default, Clone, Copy)]
pub struct Focus(pub Vec3);

pub fn run() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin { meta_check: bevy::asset::AssetMetaCheck::Never, file_path: std::env::var("MESO_ASSETS").unwrap_or("assets".into()), ..default() })
            .set(bevy::render::RenderPlugin { synchronous_pipeline_compilation: std::env::var("MESO_SHOT").is_ok(), ..default() })
            .set(WindowPlugin { primary_window: Some(shot::window()), ..default() }),
    );
    app.add_plugins((
        MaterialPlugin::<ExtendedMaterial<StandardMaterial, ground::Ground>>::default(),
        MaterialPlugin::<ExtendedMaterial<StandardMaterial, grass::Grass>>::default(),
    ));
    app.init_resource::<Focus>();
    // MESO_OFF="grass,town" leaves parts out, to find which one causes a problem
    let off = std::env::var("MESO_OFF").unwrap_or_default();
    app.add_plugins((shot::plugin, sky::plugin, light::plugin, cars::plugin));
    if !off.contains("ground") { app.add_plugins(ground::plugin); } else { app.insert_resource(ground::GroundReady(default())); }
    if !off.contains("storm") { app.add_plugins((storm::plugin, sound::plugin)); }
    if !off.contains("grass") { app.add_plugins(grass::plugin); }
    if !off.contains("funnel") { app.add_plugins((funnel::plugin, gust::plugin)); }
    if !off.contains("town") { app.add_plugins((paving::plugin, town::plugin, wreck::plugin)); }
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(web::plugin);
    app.run();
}
