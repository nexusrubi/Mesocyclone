//! The clock: moves the sun, brings up the moon at night, sets the camera's exposure, and makes lightning.
use crate::{shot::Shot, storm::Weather};
use bevy::{camera::Exposure, light::light_consts::lux, prelude::*};
use sim::storm::Rng;

/// Everything that depends on the time of day.
#[derive(Resource)]
pub struct Sky {
    /// 0 to 24.
    pub hour: f32,
    /// Hours that pass each second.
    pub pace: f32,
    /// Towards the sun, or the moon at night.
    pub dir: Vec3,
    /// 0 by day, 1 at night.
    pub night: f32,
    /// Brightness and color of the clouds and the tornado.
    pub nits: f32,
    pub tint: Vec3,
    pub flash: f32,
    /// Where the last lightning was, seen from the camera, and how far away in metres.
    pub bolt: Vec3,
    pub bolt_far: f32,
    /// Counts the strikes, so others can notice a new one.
    pub strikes: u32,
}
#[derive(Component)]
pub struct Sunlight;
#[derive(Component)]
struct Bolt(f32);
#[derive(Resource)]
struct Spark { rng: Rng, next: f32, pulses: Vec<(f32, f32)>, hot: Handle<StandardMaterial> }

pub fn plugin(app: &mut App) {
    let var = |k: &str| std::env::var(k).ok().and_then(|v| v.parse().ok());
    let still = std::env::var("MESO_SHOT").is_ok();
    // a day lasts 40 minutes
    app.insert_resource(Sky { hour: var("MESO_HOUR").or(crate::shot::hour()).unwrap_or(19.3), pace: var("MESO_PACE").unwrap_or(if still { 0.0 } else { 24.0 / 2400.0 }), dir: Vec3::Y, night: 0.0, nits: 9000.0, tint: Vec3::ONE, flash: 0.0, bolt: Vec3::Z, bolt_far: 3000.0, strikes: 0 })
        .add_systems(Startup, setup).add_systems(PreUpdate, turn).add_systems(Update, painted).add_systems(Update, lightning.run_if(resource_exists::<Weather>));
}
fn setup(mut commands: Commands, mut mats: ResMut<Assets<StandardMaterial>>, shot: Res<Shot>) {
    let hot = mats.add(StandardMaterial { base_color: Color::BLACK, emissive: LinearRgba::rgb(16.0, 19.0, 30.0), unlit: false, ..default() });
    commands.insert_resource(Spark { rng: Rng::new(shot.seed ^ 77), next: 1.2, pulses: vec![], hot });
}
/// Height of the sun, as sine and direction.
fn sun(hour: f32) -> Vec3 {
    let p = (hour - 6.0) / 15.0;
    let el = 1.257 * (std::f32::consts::PI * p).sin().max(-0.6);
    // below the horizon it keeps sinking the same way
    let el = if (0.0..=1.0).contains(&p) { el } else { -(if p > 1.0 { p - 1.0 } else { -p }).min(0.3) * 3.9 };
    let az = (33.0 - 273.0 * p.clamp(-0.1, 1.1)).to_radians();
    Vec3::new(az.cos() * el.cos(), el.sin(), az.sin() * el.cos())
}
const MOON: Vec3 = Vec3::new(0.42, 0.62, -0.66);
/// Stops of a curve over the sun's height in degrees.
fn curve(at: f32, stops: &[(f32, Vec4)]) -> Vec4 {
    let k = stops.partition_point(|s| s.0 < at);
    if k == 0 { return stops[0].1; }
    if k == stops.len() { return stops[k - 1].1; }
    let (a, b) = (stops[k - 1], stops[k]);
    a.1.lerp(b.1, (at - a.0) / (b.0 - a.0))
}
fn turn(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mut sky: ResMut<Sky>, mut light: Query<(&mut DirectionalLight, &mut Transform), With<Sunlight>>, mut cam: Query<&mut Exposure>) {
    if keys.just_pressed(KeyCode::KeyT) { sky.hour += 1.0; }
    sky.hour = (sky.hour + sky.pace * time.delta_secs()).rem_euclid(24.0);
    let s = sun(sky.hour);
    let up = s.y.asin().to_degrees();
    // exposure, then how bright clouds look (1 = by day)
    let e = curve(up, &[(-9.0, Vec4::new(6.6, 0.22, 1.0, 0.0)), (-4.0, Vec4::new(8.4, 0.20, 0.75, 0.0)), (0.0, Vec4::new(10.6, 0.42, 0.35, 0.0)), (6.0, Vec4::new(12.5, 0.78, 0.08, 0.0)), (13.0, Vec4::new(13.35, 1.0, 0.0, 0.0))]);
    let t = curve(up, &[(-9.0, Vec4::new(0.55, 0.72, 1.15, 0.0)), (-3.0, Vec4::new(0.85, 0.74, 1.0, 0.0)), (1.0, Vec4::new(1.30, 0.80, 0.62, 0.0)), (7.0, Vec4::new(1.18, 0.92, 0.76, 0.0)), (16.0, Vec4::ONE)]);
    (sky.night, sky.tint) = (e.z, t.xyz());
    sky.nits = 9000.0 * e.y * 2f32.powf(e.x - 13.35);
    let moon = up < -7.0;
    sky.dir = if moon { MOON.normalize() } else { s.with_y(s.y.max(0.02)).normalize() };
    for (mut l, mut at) in &mut light {
        l.illuminance = if moon { 150.0 } else { lux::RAW_SUNLIGHT };
        l.color = if moon { Color::srgb(0.72, 0.82, 1.0) } else { Color::WHITE };
        *at = Transform::from_translation(if moon { MOON } else { s }).looking_at(Vec3::ZERO, Vec3::Y);
    }
    for mut c in &mut cam { c.ev100 = e.x; }
}
#[allow(clippy::too_many_arguments)]
fn lightning(mut commands: Commands, time: Res<Time>, w: Res<Weather>, mut sky: ResMut<Sky>, mut spark: ResMut<Spark>, mut meshes: ResMut<Assets<Mesh>>, cam: Single<&Transform, With<Camera3d>>, mut bolts: Query<(Entity, &mut Bolt, &mut Visibility)>, mut glow: ResMut<GlobalAmbientLight>) {
    let (dt, power) = (time.delta_secs(), w.storm.form[0] as f32);
    spark.next -= dt;
    if spark.next < 0.0 && power > 0.5 {
        let (a, b, c) = (spark.rng.unit() as f32, spark.rng.unit() as f32, spark.rng.unit() as f32);
        spark.next = 1.2 + 6.5 * a * a;
        // most of it comes down in the rain, north-east of the tornado
        let r = 700.0 + 2300.0 * b;
        let foot = Vec3::new(w.storm.x as f32 + 900.0 + (c * 9.0).cos() * r, 0.0, w.storm.z as f32 - 700.0 + (c * 9.0).sin() * r);
        let to = foot - cam.translation;
        (sky.bolt, sky.bolt_far) = (to.with_y(700.0).normalize(), to.length());
        sky.strikes += 1;
        // one strike is several quick flashes
        spark.pulses = (0..2 + (a * 3.0) as usize).map(|k| (k as f32 * (0.06 + 0.07 * b), if k == 0 { 1.0 } else { 0.35 + 0.6 * c })).collect();
        if b < 0.62 && to.length() > 260.0 {
            let mesh = meshes.add(bolt(&mut spark.rng, foot, cam.translation));
            commands.spawn((Bolt(0.34), Mesh3d(mesh), MeshMaterial3d(spark.hot.clone()), Transform::default(), bevy::light::NotShadowCaster));
        }
    }
    let mut now = 0.0f32;
    for p in &mut spark.pulses { p.0 -= dt; if p.0 < 0.0 { now = now.max(p.1 * (p.0 * 11.0).exp()); } }
    sky.flash = if now > 0.01 { now } else { 0.0 };
    // the ground lights up too: far more visible at night
    glow.color = Color::srgb(0.75, 0.84, 1.0);
    glow.brightness = sky.flash * (900.0 / (1.0 + sky.bolt_far / 1500.0)) * (0.12 + sky.night);
    for (e, mut b, mut v) in &mut bolts {
        b.0 -= dt;
        *v = if sky.flash > 0.25 { Visibility::Inherited } else { Visibility::Hidden };
        if b.0 < 0.0 { commands.entity(e).despawn(); }
    }
}
/// A forked, jagged channel from the cloud to the ground, as thin ribbons that face the camera.
fn bolt(r: &mut Rng, foot: Vec3, eye: Vec3) -> Mesh {
    let side = (foot - eye).cross(Vec3::Y).normalize_or(Vec3::X);
    let thick = (foot.distance(eye) * 0.0011).max(0.25);
    let (mut pos, mut idx) = (Vec::<[f32; 3]>::new(), Vec::<u32>::new());
    let mut arm = |r: &mut Rng, from: Vec3, to: Vec3, n: usize, w: f32| {
        let mut pts = vec![from];
        for k in 1..=n { let t = k as f32 / n as f32; let j = from.distance(to) * 0.045 * (1.0 - t); pts.push(from.lerp(to, t) + side * (r.unit() as f32 - 0.5) * 2.0 * j + Vec3::new(r.unit() as f32 - 0.5, 0.4 * (r.unit() as f32 - 0.5), r.unit() as f32 - 0.5) * j); }
        for s in pts.windows(2) {
            let b = pos.len() as u32;
            for (p, k) in [(s[0], -1.0), (s[0], 1.0), (s[1], 1.0), (s[1], -1.0)] { pos.push((p + side * w * k).to_array()); }
            idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        pts
    };
    let top = foot + Vec3::new((r.unit() as f32 - 0.5) * 500.0, 560.0, (r.unit() as f32 - 0.5) * 500.0);
    let main = arm(r, top, foot, 26, thick);
    for _ in 0..5 { let k = 3 + (r.unit() * 16.0) as usize; let a = main[k]; let end = a + side * (r.unit() as f32 - 0.5) * 420.0 - Vec3::Y * (60.0 + a.y * 0.45 * r.unit() as f32); arm(r, a, end, 9, thick * 0.45); }
    // both sides, so it is seen from anywhere
    let back: Vec<u32> = idx.as_chunks::<3>().0.iter().flat_map(|t| [t[0], t[2], t[1]]).collect();
    idx.extend(back);
    let n = pos.len();
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; n]).with_inserted_indices(bevy::mesh::Indices::U32(idx))
}

/// Browsers and phones that cannot gather light from the sky get a small painted one: bright at the horizon, blue above, warm ground below.
fn painted(mut commands: Commands, device: Res<bevy::render::renderer::RenderDevice>, sky: Res<Sky>, mut images: ResMut<Assets<Image>>, cam: Single<(Entity, Option<&mut EnvironmentMapLight>), With<Camera3d>>, mut made: Local<bool>) {
    if device.limits().max_storage_textures_per_shader_stage >= 6 && std::env::var("MESO_PAINT").is_err() { return; }
    let (e, light) = cam.into_inner();
    let (tint, intensity) = (sky.tint, sky.nits * 0.8);
    if let Some(mut l) = light { if *made { l.intensity = intensity; return; } }
    *made = true;
    let mut cube = |size: u32, mips: u32, blur: f32| {
        let mut data = Vec::new();
        for face in 0..6 { for mip in 0..mips {
            let n = (size >> mip).max(1);
            // rougher surfaces see a softer sky
            let soft = 0.12 + blur + 0.9 * mip as f32 / mips.max(2) as f32;
            for y in 0..n { for x in 0..n {
                let (u, v) = ((x as f32 + 0.5) / n as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / n as f32 * 2.0);
                let up = match face { 2 => 1.0, 3 => -1.0, _ => v } / (1.0 + u * u + v * v).sqrt();
                let sky = Vec3::new(0.95, 0.98, 1.0).lerp(Vec3::new(0.30, 0.46, 0.78), up.max(0.0).sqrt()) * tint;
                let c = Vec3::new(0.20, 0.19, 0.14).lerp(sky, (0.5 + up / (2.0 * soft)).clamp(0.0, 1.0));
                for c in [c.x, c.y, c.z, 1.0] { data.extend_from_slice(&half::f16::from_f32(c).to_le_bytes()); }
            } }
        } }
        use bevy::render::render_resource::*;
        let mut i = Image::new_uninit(Extent3d { width: size, height: size, depth_or_array_layers: 6 }, TextureDimension::D2, TextureFormat::Rgba16Float, bevy::asset::RenderAssetUsages::RENDER_WORLD);
        i.texture_descriptor.mip_level_count = mips;
        i.data = Some(data);
        i.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
        images.add(i)
    };
    commands.entity(e).remove::<bevy::light::AtmosphereEnvironmentMapLight>().insert(EnvironmentMapLight { diffuse_map: cube(8, 1, 0.9), specular_map: cube(32, 6, 0.0), intensity, ..default() });
}
