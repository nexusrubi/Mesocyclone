//! Every tunable number for each vehicle. +Z is forward, +X is the vehicle's left, metres / kg / newtons.
//! "sourced" = found in research. "tuned" = chosen for gameplay, change freely.
use glam::DVec3;

const fn v(x: f64, y: f64, z: f64) -> DVec3 {
    DVec3::new(x, y, z)
}
const fn four(x: f64, y: f64, f: f64, r: f64) -> [DVec3; 4] {
    [v(x, y, f), v(-x, y, f), v(x, y, r), v(-x, y, r)]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Lower,
    Sides,
    Front,
    Record,
    /// Spike group number, so they can go in one after another.
    Spikes(u8),
}
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub part: Part,
    pub label: &'static str,
    pub secs: f64,
}
const fn st(part: Part, label: &'static str, secs: f64) -> Stage {
    Stage { part, label, secs }
}
#[derive(Clone, Copy, Debug)]
pub struct Spike {
    pub at: DVec3,
    pub dir: DVec3,
    pub len: f64,
    /// Name of the part in the model that slides, if the model has one.
    pub node: Option<&'static str>,
    pub stage: u8,
}
const fn down(at: DVec3, len: f64) -> Spike {
    Spike { at, dir: v(0.0, -1.0, 0.0), len, node: None, stage: 1 }
}
#[derive(Clone, Copy, Debug)]
pub struct Hull {
    pub x: f64,
    pub z: f64,
    pub bottom: f64,
    pub top: f64,
}
#[derive(Debug)]
pub struct Spec {
    pub id: &'static str,
    pub name: &'static str,
    pub base: &'static str,
    pub how: &'static str,
    pub mass: f64,
    pub hp: f64,
    pub top: f64,
    pub com_z: f64,
    pub wheels: &'static [DVec3],
    pub radius: f64,
    pub hull: Hull,
    pub lift: f64,
    pub drop_to: f64,
    pub skirt: Option<(f64, f64)>,
    pub area: DVec3,
    pub cd: (f64, f64),
    pub stages: &'static [Stage],
    pub spikes: &'static [Spike],
    pub depth: f64,
    pub hold: f64,
    pub soft: f64,
    pub sealed_lift: f64,
}

pub static VEHICLES: [Spec; 5] = [
    Spec {
        id: "d1", name: "Dominator 1", base: "2007 Chevy Tahoe",
        how: "Hydraulics drop the whole body until the rubber skirt seals on the ground. It has no spikes, so strong wind can slide it.",
        mass: 3630.0 /* sourced */, hp: 320.0, top: 49.0, com_z: 0.1,
        wheels: &four(0.76, 0.4, 1.78, -1.58), radius: 0.4,
        hull: Hull { x: 1.1, z: 2.85, bottom: 0.09, top: 2.05 }, lift: 0.13, drop_to: -0.35, skirt: None,
        area: v(11.5, 13.0, 4.3), cd: (0.72, 0.5),
        stages: &[st(Part::Lower, "Hydraulics down", 7.0)],
        spikes: &[], depth: 0.0, hold: 0.0, soft: 1.0, sealed_lift: 0.0,
    },
    Spec {
        id: "d2", name: "Dominator 2", base: "2011 GMC Yukon XL",
        how: "Hydraulics drop the body to the ground, then spikes punch 4 to 5 inches in. They bite best on pavement.",
        mass: 4100.0, hp: 352.0, top: 51.0, com_z: 0.0,
        wheels: &four(0.92, 0.47, 1.61, -1.66), radius: 0.47,
        hull: Hull { x: 1.2, z: 2.85, bottom: 0.13, top: 2.05 }, lift: 0.1, drop_to: -0.4, skirt: None,
        area: v(11.5, 13.5, 4.5), cd: (0.7, 0.45),
        stages: &[st(Part::Lower, "Hydraulics down", 6.0), st(Part::Spikes(1), "Ground spikes", 4.0)],
        spikes: &[down(v(0.95, 0.2, 2.2), 0.33), down(v(-0.95, 0.2, 2.2), 0.33), down(v(0.95, 0.2, -2.3), 0.33), down(v(-0.95, 0.2, -2.3), 0.33)],
        depth: 0.12 /* sourced: 4-5 in */, hold: 8000.0, soft: 0.65, sealed_lift: -0.02,
    },
    Spec {
        id: "d3", name: "Dominator 3", base: "Ford F-350 Super Duty",
        how: "Air suspension dumps, the body sits on its skirt, then hydraulic spikes anchor it.",
        mass: 4990.0 /* sourced: 11,000 lb */, hp: 400.0, top: 47.0, com_z: 0.1,
        wheels: &four(0.84, 0.43, 1.97, -1.79), radius: 0.43,
        hull: Hull { x: 1.38, z: 3.15, bottom: 0.1, top: 2.15 }, lift: 0.14, drop_to: -0.4, skirt: None,
        area: v(13.2, 16.0, 5.3), cd: (0.7, 0.5),
        stages: &[st(Part::Lower, "Air bags dump", 5.5), st(Part::Spikes(1), "Ground spikes", 4.5)],
        spikes: &[down(v(1.05, 0.2, 2.7), 0.4), down(v(-1.05, 0.2, 2.7), 0.4), down(v(1.05, 0.2, -2.6), 0.4), down(v(-1.05, 0.2, -2.6), 0.4)],
        depth: 0.2, hold: 12500.0, soft: 0.75, sealed_lift: -0.03,
    },
    Spec {
        id: "tiv2", name: "TIV 2", base: "Dodge Ram 3500, six wheels",
        how: "Air bags dump, side flaps drop, then the front flap. Side spikes go in one after the other, rear spikes last.",
        mass: 6486.0 /* 14,300 lb, from the player's notes */, hp: 625.0, top: 45.0 /* sourced: over 100 mph */, com_z: -0.6,
        wheels: &[v(0.9, 0.47, 2.0), v(-0.9, 0.47, 2.0), v(-1.04, 0.47, -1.44), v(-0.73, 0.47, -1.44), v(-1.04, 0.47, -2.46), v(-0.73, 0.47, -2.46), v(1.04, 0.47, -1.44), v(0.73, 0.47, -1.44), v(1.04, 0.47, -2.46), v(0.73, 0.47, -2.46)],
        radius: 0.47,
        hull: Hull { x: 1.2, z: 3.2, bottom: 0.3, top: 2.3 }, lift: 0.02, drop_to: -0.13, skirt: Some((0.45, 0.325)),
        area: v(14.0, 16.0, 5.6), cd: (0.85, 0.65),
        // order from the player's notes: air bags, both side flaps, front flap, one side spike, the other, rear pair
        stages: &[st(Part::Lower, "Air bags", 4.0), st(Part::Sides, "Side flaps", 3.5), st(Part::Front, "Front flap", 3.0), st(Part::Spikes(1), "Left spike", 2.7), st(Part::Spikes(2), "Right spike", 2.7), st(Part::Spikes(3), "Rear spikes", 3.0)],
        spikes: &[
            Spike { at: v(1.38, 0.61, 1.692), dir: v(0.41, -0.910, 0.06), len: 1.5, node: Some("Left_spike"), stage: 1 },
            Spike { at: v(-1.38, 0.61, 1.692), dir: v(-0.41, -0.910, 0.06), len: 1.5, node: Some("Right_spike"), stage: 2 },
            Spike { at: v(0.76, 0.37, -3.302), dir: v(0.5, -0.86, -0.04), len: 1.3, node: None, stage: 3 },
            Spike { at: v(-0.76, 0.37, -3.302), dir: v(-0.5, -0.86, -0.04), len: 1.3, node: None, stage: 3 },
        ],
        depth: 0.9 /* 36 to 40 in, from the player's notes */, hold: 25000.0, soft: 1.1, sealed_lift: 0.06,
    },
    Spec {
        id: "meso", name: "Mobile mesonet", base: "Pickup with your instrument rack",
        how: "Not armored. Park it, record wind and pressure, then leave before the tornado arrives.",
        mass: 2700.0, hp: 390.0, top: 54.0, com_z: 0.15,
        wheels: &four(0.84, 0.4, 1.85, -1.75), radius: 0.4,
        hull: Hull { x: 0.95, z: 2.8, bottom: 0.38, top: 1.9 }, lift: 0.0, drop_to: 0.0, skirt: None,
        area: v(9.5, 10.5, 3.6), cd: (0.95, 0.6),
        stages: &[st(Part::Record, "Instruments recording", 4.0)],
        spikes: &[], depth: 0.0, hold: 0.0, soft: 1.0, sealed_lift: 0.55,
    },
];
pub fn by_id(id: &str) -> Option<&'static Spec> {
    VEHICLES.iter().find(|s| s.id == id)
}
