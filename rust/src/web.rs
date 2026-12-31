//! The browser version: the page around the canvas gives the big files, presses the pedals and reads the gauges through these functions.
use crate::{cars::{Drive, Garage, Switch}, sky::Sky, storm::Weather};
use bevy::prelude::*;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[derive(Default)]
struct Link { gas: f64, brake: f64, steer: f64, hand: bool, taps: Vec<String>, gauges: String }
thread_local!(static LINK: RefCell<Link> = RefCell::default());

/// The building models and their pictures, fetched by the page before the game starts.
#[wasm_bindgen]
pub fn give(models: Vec<u8>, sheets: Vec<u8>) { crate::models::give(models, sheets); }
/// Starts the game with a vehicle, a kind of tornado ("" for a surprise) and an hour of the day.
#[wasm_bindgen]
pub fn play(car: String, tornado: String, hour: f32) { crate::shot::choose(car, tornado, hour); crate::run(); }
/// Pedals and wheel, -1 to 1. Added to the keyboard.
#[wasm_bindgen]
pub fn pad(gas: f64, brake: f64, steer: f64, hand: bool) { LINK.with_borrow_mut(|l| (l.gas, l.brake, l.steer, l.hand) = (gas, brake, steer, hand)); }
/// A button: deploy, repair, lights, hour, storm, or car:<id>.
#[wasm_bindgen]
pub fn tap(what: String) { LINK.with_borrow_mut(|l| l.taps.push(what)); }
/// What the gauges show, as JSON.
#[wasm_bindgen]
pub fn gauges() -> String { LINK.with_borrow(|l| l.gauges.clone()) }

pub fn plugin(app: &mut App) { app.add_systems(PreUpdate, press).add_systems(PostUpdate, show); }
fn press(mut cars: Query<&mut Drive>, mut garage: ResMut<Garage>, mut sky: ResMut<Sky>, mut lights: ResMut<Switch>, weather: Option<ResMut<Weather>>) {
    let taps = LINK.with_borrow_mut(|l| std::mem::take(&mut l.taps));
    let mut weather = weather;
    for t in taps {
        match t.as_str() {
            "deploy" => for mut d in &mut cars { let _ = d.car.toggle_deploy(); },
            "repair" => for mut d in &mut cars { d.car.repair(); },
            "lights" => *lights = lights.next(),
            "hour" => sky.hour += 1.0,
            "storm" => if let (Some(w), Ok(d)) = (&mut weather, cars.single()) {
                // a full-grown tornado a short drive ahead, coming this way
                let (f, p) = (d.car.fwd().with_y(0.0).normalize_or_zero(), d.car.pos);
                w.storm = sim::storm::Storm::new(None, None, (p.x.abs() * 1000.0 + p.z.abs() * 77.0 + sky.hour as f64 * 1e4) as u64);
                w.storm.mature();
                (w.storm.x, w.storm.z, w.storm.v) = (p.x + f.x * 700.0 + f.z * 160.0, p.z + f.z * 700.0 - f.x * 160.0, 5.0);
                w.storm.dir = (p.x - w.storm.x).atan2(p.z - w.storm.z) + 0.12;
            },
            t => if let Some(id) = t.strip_prefix("car:") { garage.0 = id.into(); },
        }
    }
    LINK.with_borrow(|l| for mut d in &mut cars { d.pad = [l.gas, l.brake, l.steer, l.hand as u8 as f64]; });
}
fn show(cars: Query<&Drive>, sky: Res<Sky>, weather: Option<Res<Weather>>, inside: Res<crate::funnel::Inside>, mut n: Local<u32>) {
    *n += 1;
    if *n % 6 != 0 { return; }
    let (Ok(d), Some(w)) = (cars.single(), weather) else { return };
    let (c, s) = (&d.car, &w.storm);
    let (dx, dz, f) = (s.x - c.pos.x, s.z - c.pos.z, c.fwd());
    // degrees to the right of where the nose points; +X is to the left
    let bearing = (f.x.atan2(f.z) - dx.atan2(dz)).to_degrees().rem_euclid(360.0);
    let stage = c.running().map_or("", |s| s.label);
    let state = if c.torn && c.spec.spikes.is_empty() { "Seal broken" } else { c.state_name() };
    let text = format!(r#"{{"mph":{:.0},"wind":{:.0},"far":{:.0},"bearing":{:.0},"phase":"{}","kind":"{}","ef":"{}","down":{},"state":"{}","stage":"{}","want":{},"torn":{},"strain":{:.2},"hour":{:.2},"inside":{:.2},"car":"{}"}}"#,
        c.speed().abs() * 2.237, c.wind.with_y(0.0).length() * 2.237, dx.hypot(dz), bearing, s.phase.name(), s.kind.info().name, sim::damage::ef(s.shape.wind).map_or("EFU".into(), |e| format!("EF{e}")), s.down(),
        state, stage, c.want, c.torn, c.out.strain, sky.hour, inside.0, c.spec.id);
    LINK.with_borrow_mut(|l| l.gauges = text);
}
