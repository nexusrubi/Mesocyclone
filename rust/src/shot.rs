//! Test mode: MESO_SHOT=out.png renders a fixed scene, saves it and quits. MESO_CAR, MESO_CAM="x,y,z,tx,ty,tz", MESO_SIZE="1280x720", MESO_FRAMES,
//! MESO_TORNADO, MESO_STORM, MESO_SEED, MESO_MATURE=1 and MESO_AT="x,z" for the storm.
use bevy::{prelude::*, render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured}, time::TimeUpdateStrategy};
use sim::storm::{Class, Kind, CLASSES, KINDS};
use std::{env::var, io::Write, process::{Child, Command, Stdio}, time::{Duration, Instant}};

#[derive(Resource, Clone, Default)]
pub struct Shot { pub path: Option<String>, pub car: String, pub cam: Option<[f32; 6]>, frames: u32, pub tornado: Option<Kind>, pub class: Option<Class>, pub seed: u64, pub mature: bool, pub at: [f64; 2], /** Seconds of storm before the picture. */ pub run: f64, /** Camera keys: second, then where it is and what it looks at. */ pub path_keys: Vec<[f32; 7]>, /** Throttle while filming. */ pub gas: Option<f64>, pub secs: f32, pub now: f32 }
impl Shot {
    pub fn video(&self) -> bool { self.secs > 0.0 }
    /// Camera for this moment of a video, eased through its keys.
    pub fn view(&self) -> Option<[f32; 6]> {
        let k = &self.path_keys;
        if k.is_empty() { return self.cam; }
        let i = k.iter().rposition(|k| k[0] <= self.now).unwrap_or(0);
        let (a, b) = (k[i], k[(i + 1).min(k.len() - 1)]);
        let (before, after) = (k[i.saturating_sub(1)], k[(i + 2).min(k.len() - 1)]);
        let t = if b[0] > a[0] { ((self.now - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0) } else { 0.0 };
        Some(std::array::from_fn(|n| { let (p, q, r, s) = (before[n + 1], a[n + 1], b[n + 1], after[n + 1]); 0.5 * (2.0 * q + (r - p) * t + (2.0 * p - 5.0 * q + 4.0 * r - s) * t * t + (3.0 * q - p - 3.0 * r + s) * t * t * t) }))
    }
}
/// Sends finished frames to ffmpeg in order.
#[derive(Resource)]
struct Film { out: Child, waiting: std::collections::BTreeMap<u32, Vec<u8>>, next: u32, total: u32, sent: u32, began: Instant }
#[derive(Component)]
struct Frame(u32);
const FPS: u32 = 24;

/// What the player picked on the page before the game starts.
static PICK: std::sync::OnceLock<(String, String, f32)> = std::sync::OnceLock::new();
#[cfg(target_arch = "wasm32")]
pub fn choose(car: String, tornado: String, hour: f32) { let _ = PICK.set((car, tornado, hour)); }
pub fn hour() -> Option<f32> { PICK.get().map(|p| p.2) }
fn now() -> u64 {
    #[cfg(target_arch = "wasm32")]
    return js_sys::Date::now() as u64;
    #[cfg(not(target_arch = "wasm32"))]
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)
}
pub fn window() -> Window {
    let size = var("MESO_SIZE").ok().and_then(|s| { let (w, h) = s.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }).unwrap_or((1280, 720));
    Window { title: "Mesocyclone".into(), resolution: size.into(), canvas: Some("#game".into()), fit_canvas_to_parent: true, ..default() }
}
pub fn plugin(app: &mut App) {
    let cam = var("MESO_CAM").ok().and_then(|s| s.split(',').map(|v| v.trim().parse().ok()).collect::<Option<Vec<f32>>>()?.try_into().ok());
    let tornado = var("MESO_TORNADO").ok().or(PICK.get().map(|p| p.1.clone())).and_then(|v| KINDS.iter().find(|k| k.id == v)).map(|k| k.kind);
    let class = var("MESO_STORM").ok().and_then(|v| CLASSES.iter().find(|k| k.id == v)).map(|k| k.class);
    let at = var("MESO_AT").ok().and_then(|s| { let (x, z) = s.split_once(',')?; Some([x.parse().ok()?, z.parse().ok()?]) }).unwrap_or([-330.0, 780.0]);
    let seed = var("MESO_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| now());
    let run = var("MESO_RUN").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let path_keys = var("MESO_PATH").map(|s| s.split(';').filter_map(|k| k.split(',').map(|v| v.trim().parse().ok()).collect::<Option<Vec<f32>>>()?.try_into().ok()).collect()).unwrap_or_default();
    let secs = var("MESO_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let gas = var("MESO_GAS").ok().and_then(|v| v.parse().ok());
    let shot = Shot { path_keys, secs, gas, now: 0.0, run, tornado, class, at, seed, mature: var("MESO_MATURE").is_ok(), path: var("MESO_SHOT").ok(), car: var("MESO_CAR").ok().or(PICK.get().map(|p| p.0.clone())).unwrap_or("d3".into()), cam, frames: var("MESO_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(24) };
    if shot.video() {
        let w = window().resolution;
        let size = format!("{}x{}", w.physical_width(), w.physical_height());
        let out = Command::new("ffmpeg").args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size, "-r", &FPS.to_string(), "-i", "-", "-c:v", "libx264", "-preset", "veryfast", "-crf", "14", "-pix_fmt", "yuv420p", shot.path.as_deref().unwrap()]).stdin(Stdio::piped()).spawn().expect("ffmpeg");
        app.insert_resource(Film { out, waiting: default(), next: 0, total: (shot.secs * FPS as f32) as u32, sent: 0, began: Instant::now() })
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / FPS as f64))).add_systems(Update, film).add_observer(develop);
    } else if shot.path.is_some() { app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(33))).add_systems(Update, take); }
    app.insert_resource(shot);
}
fn loaded(server: &AssetServer, roots: &Query<&WorldAssetRoot>, ready: &Option<Res<crate::ground::GroundReady>>, town: &Option<Res<crate::town::Town>>) -> bool {
    ready.is_some() && !town.as_ref().is_some_and(|t| t.is_empty()) && roots.iter().all(|r| server.is_loaded_with_dependencies(&r.0))
}
fn film(mut commands: Commands, mut shot: ResMut<Shot>, server: Res<AssetServer>, roots: Query<&WorldAssetRoot>, ready: Option<Res<crate::ground::GroundReady>>, town: Option<Res<crate::town::Town>>, mut film: ResMut<Film>, mut clock: ResMut<Time<Virtual>>, mut warm: Local<u32>) {
    // nothing happens until everything has loaded and the camera rolls
    if *warm < shot.frames { clock.pause(); if loaded(&server, &roots, &ready, &town) { *warm += 1; film.began = Instant::now(); } return; }
    clock.unpause();
    if film.sent < film.total {
        commands.spawn((Screenshot::primary_window(), Frame(film.sent)));
        film.sent += 1;
        shot.now += 1.0 / FPS as f32;
    }
}
fn develop(on: On<ScreenshotCaptured>, frames: Query<&Frame>, mut film: ResMut<Film>, mut exit: MessageWriter<AppExit>) {
    let Ok(f) = frames.get(on.entity) else { return };
    let film = &mut *film;
    film.waiting.insert(f.0, on.image.clone().try_into_dynamic().unwrap().to_rgba8().into_raw());
    while let Some(d) = film.waiting.remove(&film.next) {
        film.out.stdin.as_mut().unwrap().write_all(&d).unwrap();
        film.next += 1;
        if film.next % 12 == 0 { eprintln!("frame {} of {}, {:.2} s each", film.next, film.total, film.began.elapsed().as_secs_f32() / film.next as f32); }
    }
    if film.next == film.total { drop(film.out.stdin.take()); let _ = film.out.wait(); exit.write(AppExit::Success); }
}
fn take(mut commands: Commands, shot: Res<Shot>, server: Res<AssetServer>, roots: Query<&WorldAssetRoot>, ready: Option<Res<crate::ground::GroundReady>>, town: Option<Res<crate::town::Town>>, mut n: Local<u32>) {
    if ready.is_none() || town.is_some_and(|t| t.is_empty()) || !roots.iter().all(|r| server.is_loaded_with_dependencies(&r.0)) { return; }
    *n += 1;
    if *n == shot.frames {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(shot.path.clone().unwrap())).observe(|_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| { exit.write(AppExit::Success); });
    }
}
