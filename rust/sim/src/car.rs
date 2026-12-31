//! Vehicle physics: rigid body, suspension, tires, wind load, skirts and spikes. No graphics in here.
use crate::{terrain::*, vehicles::*};
use glam::{DQuat, DVec3};

const G: f64 = 9.81;
const RHO: f64 = 1.1;
pub const MPH: f64 = 2.23694;
const SAG: f64 = 0.17; // how far the springs sit compressed at rest

#[derive(Default, Clone, Copy, Debug)]
pub struct Input {
    pub gas: f64,
    pub brake: f64,
    pub steer: f64,
    pub hand: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum State {
    #[default]
    Driving,
    Deploying,
    PackingUp,
    LockedDown,
    Sliding,
    SpikesTorn,
    Airborne,
    RolledOver,
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Readout {
    pub side: f64,
    pub lift: f64,
    pub gap: f64,
    pub seal: f64,
    pub strain: f64,
    pub state: State,
    pub rpm: f64,
    pub air: bool,
}
#[derive(Clone, Debug)]
pub struct Wheel {
    pub at: DVec3,
    pub front: bool,
    pub load: f64,
    pub k: f64,
    pub c: f64,
    /// Height of the hub reference above the ground.
    pub h: f64,
    pub x: f64,
    pub spin: f64,
    pub n: f64,
    pub slip: f64,
    mate: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub local: DVec3,
    pub at: DVec3,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refuse {
    Moving,
    Airborne,
}

#[derive(Clone, Debug)]
pub struct Car {
    pub spec: &'static Spec,
    pub com: DVec3,
    pub pos: DVec3,
    pub q: DQuat,
    pub vel: DVec3,
    pub om: DVec3,
    inertia: DVec3,
    pub wheels: Vec<Wheel>,
    points: Vec<DVec3>,
    /// How far each deploy stage has run, 0 to 1, in the order of `spec.stages`.
    pub stage: Vec<f64>,
    pub want: bool,
    pub anchors: Vec<Anchor>,
    /// The spikes have snapped. They stay broken until the vehicle is repaired.
    pub torn: bool,
    /// In a crosswind the windward flap goes first: +1 left, -1 right, 0 together.
    pub lead: f64,
    pub input: Input,
    pub steer: f64,
    pub gas: f64,
    pub brk: f64,
    pub gear: usize,
    shift: f64,
    pub wind: DVec3,
    pub out: Readout,
    force: DVec3,
    torque: DVec3,
}

impl Car {
    pub fn new(spec: &'static Spec, x: f64, z: f64, yaw: f64) -> Self {
        let h = spec.hull;
        let (w, l, t, m) = (2.0 * h.x, 2.0 * h.z, h.top - h.bottom, spec.mass / 12.0);
        // springs are sized from the static load on each axle, so it sits level
        let avg = |front: bool| {
            let a: Vec<f64> = spec.wheels.iter().filter(|p| (p.z > 0.0) == front).map(|p| p.z).collect();
            (a.iter().sum::<f64>() / a.len() as f64, a.len() as f64)
        };
        let ((fz, fc), (rz, rc)) = (avg(true), avg(false));
        let share = (spec.com_z - rz) / (fz - rz);
        let wheels = spec.wheels.iter().map(|&p| {
            let front = p.z > 0.0;
            let load = spec.mass * G * if front { share / fc } else { (1.0 - share) / rc };
            let k = load / SAG;
            let mate = spec.wheels.iter().position(|b| b.x == -p.x && b.z == p.z).expect("wheel has a mate");
            Wheel { at: p, front, load, k, c: (k * load / G).sqrt(), h: spec.lift, x: SAG, spin: 0.0, n: 0.0, slip: 0.0, mate }
        }).collect();
        let mut points = Vec::new();
        for (a, b) in [(1.0, 0.8), (1.0, 0.0), (1.0, -0.8), (0.6, 1.0), (0.6, -1.0)] {
            for s in [1.0, -1.0] {
                points.push(DVec3::new(s * a * h.x, h.bottom, b * h.z));
            }
        }
        for a in [1.0, -1.0] {
            for b in [0.35, -0.6] {
                points.push(DVec3::new(a * h.x * 0.7, h.top, b * h.z));
            }
        }
        Self {
            spec, com: DVec3::new(0.0, 0.8, spec.com_z),
            pos: DVec3::new(x, height(x, z) + spec.lift + 0.8, z), q: DQuat::from_rotation_y(yaw),
            vel: DVec3::ZERO, om: DVec3::ZERO,
            inertia: DVec3::new(m * (l * l + t * t), m * (l * l + w * w), m * (w * w + t * t)),
            wheels, points, stage: vec![0.0; spec.stages.len()], want: false, anchors: Vec::new(), torn: false, lead: 0.0,
            input: Input::default(), steer: 0.0, gas: 0.0, brk: 0.0, gear: 0, shift: 0.0, wind: DVec3::ZERO,
            out: Readout { rpm: 800.0, ..Default::default() }, force: DVec3::ZERO, torque: DVec3::ZERO,
        }
    }
    pub fn state_name(&self) -> &'static str {
        match self.out.state { State::Driving => "Driving", State::Deploying => "Deploying", State::PackingUp => "Packing up", State::LockedDown => "Locked down", State::Sliding => "Sliding", State::SpikesTorn => "Spikes snapped", State::Airborne => "Airborne", State::RolledOver => "Rolled over" }
    }
    pub fn fwd(&self) -> DVec3 { self.q * DVec3::Z }
    pub fn up(&self) -> DVec3 { self.q * DVec3::Y }
    pub fn speed(&self) -> f64 { self.vel.dot(self.fwd()) }
    pub fn deployed(&self) -> bool { self.stage.iter().all(|&s| s >= 1.0) }
    pub fn busy(&self) -> bool { self.stage.iter().any(|&s| s > 0.0) }
    /// Progress of one part, 0 if this vehicle doesn't have it.
    pub fn part(&self, p: Part) -> f64 {
        self.spec.stages.iter().position(|s| s.part == p).map_or(0.0, |i| self.stage[i])
    }
    /// The stage running right now, if any.
    pub fn running(&self) -> Option<&'static Stage> {
        if self.want { self.stage.iter().position(|&s| s < 1.0) } else { self.stage.iter().rposition(|&s| s > 0.0) }
            .map(|i| &self.spec.stages[i])
    }
    pub fn to_world(&self, p: DVec3) -> DVec3 { self.q * (p - self.com) + self.pos }
    fn vel_at(&self, p: DVec3) -> DVec3 { self.om.cross(p - self.pos) + self.vel }
    fn push(&mut self, f: DVec3, p: DVec3) {
        self.force += f;
        self.torque += (p - self.pos).cross(f);
    }

    pub fn toggle_deploy(&mut self) -> Result<(), Refuse> {
        if !self.want {
            if self.vel.length() > 1.3 { return Err(Refuse::Moving); }
            if self.out.air { return Err(Refuse::Airborne); }
        }
        self.want = !self.want;
        if self.want {
            let c = (self.q.inverse() * self.wind).x;
            self.lead = if c.abs() > 9.0 { -c.signum() } else { 0.0 };
        }
        Ok(())
    }
    /// New spikes, back on its wheels.
    pub fn repair(&mut self) {
        let f = self.fwd();
        let (x, z) = (self.pos.x, self.pos.z);
        *self = Self { wind: self.wind, ..Self::new(self.spec, x, z, f.x.atan2(f.z)) };
    }
    fn run_stages(&mut self, dt: f64) {
        let s = self.spec.stages;
        if self.want {
            if let Some(i) = self.stage.iter().position(|&v| v < 1.0) { self.stage[i] = (self.stage[i] + dt / s[i].secs).min(1.0); }
        } else if let Some(i) = self.stage.iter().rposition(|&v| v > 0.0) {
            self.stage[i] = (self.stage[i] - dt / (s[i].secs * 0.7)).max(0.0);
        }
        let mut deep: Option<f64> = None;
        for (i, st) in s.iter().enumerate() {
            if matches!(st.part, Part::Spikes(_)) { deep = Some(deep.unwrap_or(1.0).min(self.stage[i])); }
        }
        if deep.unwrap_or(0.0) < 0.95 {
            self.anchors.clear();
        } else if self.want && self.anchors.is_empty() && !self.torn {
            for k in self.spec.spikes {
                // a spike only bites if its tip is really underground
                let local = k.dir * k.len + k.at;
                let tip = self.to_world(local);
                if height(tip.x, tip.z) - tip.y > self.spec.depth * 0.3 { self.anchors.push(Anchor { local, at: tip }); }
            }
        }
    }

    pub fn step(&mut self, dt: f64) {
        let s = self.spec;
        let (h, m, i) = (s.hull, s.mass, self.input);
        self.run_stages(dt);
        self.force = DVec3::new(0.0, -m * G, 0.0);
        self.torque = DVec3::ZERO;
        let (locked, v) = (self.busy(), self.speed());
        let av = v.abs();
        let target = i.steer * (0.62 - av * 0.012).clamp(0.09, 0.62);
        let sr = (1.5 - (av * 0.025).min(0.7)) * dt;
        self.steer += (target - self.steer).clamp(-sr, sr);
        self.gas += (if locked { 0.0 } else { i.gas } - self.gas).clamp(-7.0 * dt, 4.0 * dt);
        self.brk += (if locked { 1.0 } else { i.brake } - self.brk).clamp(-8.0 * dt, 5.0 * dt);
        let (gas, brake, hand) = (self.gas, self.brk, locked || i.hand);
        // automatic gearbox: each gear has its own top speed, power follows engine revs, and drive drops during a shift
        const TOP: [f64; 5] = [0.17, 0.30, 0.47, 0.70, 1.08];
        let mut r = av / (TOP[self.gear] * s.top);
        self.shift = (self.shift - dt).max(0.0);
        if self.shift == 0.0 {
            if r > 0.62 + 0.32 * gas.abs() && self.gear < 4 && v > 0.0 {
                self.gear += 1;
                self.shift = 0.3;
            } else if self.gear > 0 && av / (TOP[self.gear - 1] * s.top) < 0.50 + 0.28 * gas.abs() {
                self.gear -= 1;
                self.shift = 0.18;
            }
            r = av / (TOP[self.gear] * s.top);
        }
        let rev = r.max(0.24 + 0.34 * gas.abs() * (1.0 - av / 7.0).max(0.0)).clamp(0.2, 1.05);
        let power = (2.35 * rev - 1.35 * rev * rev).clamp(0.0, 1.02);
        let mut drive = gas * (s.hp * 746.0 * 0.8 * power / av.max(2.4)).min(m * 5.6) * if self.shift > 0.0 { 0.3 } else { 1.0 };
        if gas.abs() < 0.05 && av > 1.0 && !locked { drive -= v.signum() * m * 0.28 * rev / (1.0 + self.gear as f64 * 0.45); }
        if v > s.top || (gas < 0.0 && v < -9.0) { drive = 0.0; }
        let ride = s.lift + (s.drop_to - s.lift) * self.part(Part::Lower);

        // wheels
        let tilt = self.q.x * self.q.x + self.q.z * self.q.z;
        let mut total = 0.0;
        for j in 0..self.wheels.len() {
            let (w, mate_x) = (self.wheels[j].clone(), self.wheels[self.wheels[j].mate].x);
            let p = self.to_world(DVec3::new(w.at.x, 0.0, w.at.z));
            let wh = p.y - height(p.x, p.z) - bump(p.x, p.z);
            let (n, vp) = (normal(p.x, p.z), self.vel_at(p));
            let (x, up) = (ride + SAG - wh, vp.dot(n));
            // spring, stiffer rubber near full travel, damper softer going up than coming back, and anti-roll bar
            let wn = if x > 0.0 && tilt < 0.4 {
                (w.k * x + if x > 0.3 { w.k * 5.0 * (x - 0.3) } else { 0.0 } - w.c * if up < 0.0 { 0.75 } else { 1.15 } * up
                    + w.k * if w.front { 0.45 } else { 0.3 } * (x - mate_x.max(0.0)).clamp(-0.15, 0.15)).clamp(0.0, w.load * 5.0)
            } else { 0.0 };
            total += wn;
            self.push(n * wn, p);
            let a = if w.front { self.steer } else { 0.0 };
            let f = self.q * DVec3::new(a.sin(), 0.0, a.cos());
            let f = (f - n * n.dot(f)).normalize();
            let side = n.cross(f);
            let (vl, vs) = (vp.dot(f), vp.dot(side));
            let mu = if on_road(p.x, p.z) { 0.95 } else { 0.62 } * (1.07 - 0.07 * wn / w.load).clamp(0.75, 1.06);
            let share = w.load / (m * G);
            let mw = m * share;
            let rear = !w.front && hand;
            let mut fl = drive * share - (vl * mw * 2.0).clamp(-1.0, 1.0) * wn * 0.013;
            if brake > 0.0 || rear {
                let cap = mu * wn * (brake * 0.9).max(if rear { 1.0 } else { 0.0 });
                fl -= (vl * mw / dt * 0.3).clamp(-cap, cap);
            }
            let slip = (vs / vl.abs().max(2.0)).abs() / 0.1;
            let grip = mu * wn * (1.0 - 0.16 * (slip / 4.0 - 0.35).clamp(0.0, 1.0)) * (slip + if locked { 40.0 * vs.abs() } else { 0.0 }).tanh();
            let mut fs = -vs.signum() * (vs.abs() * mw / dt * 0.3).min(grip) * if rear && vl.abs() > 3.0 { 0.55 } else { 1.0 };
            let (want, cap) = (fl.hypot(fs), mu * wn);
            let skid = if want > cap * 0.98 { (vs.abs() / 4.0 + vl.abs() * if brake > 0.0 || rear { 0.1 } else { 0.0 }).min(1.0) } else { 0.0 };
            if want > cap { fl *= cap / want; fs *= cap / want; }
            self.push(f * fl + side * fs, p + n * 0.14);
            let w = &mut self.wheels[j];
            (w.h, w.x, w.n, w.slip) = (wh, x, wn, skid);
            if !(rear || brake > 0.9) { w.spin += vl * dt / s.radius; }
        }

        // body or skirt touching the ground
        let kp = m * G / (self.points.len() - 4) as f64 / 0.012;
        let cp = 0.5 * (kp * m / 10.0).sqrt();
        let mut body_load = 0.0;
        for j in 0..self.points.len() {
            let p = self.to_world(self.points[j]);
            let d = height(p.x, p.z) - p.y;
            if d <= 0.0 { continue; }
            let (n, vp) = (normal(p.x, p.z), self.vel_at(p));
            let vn = vp.dot(n);
            let load = (kp * d.min(0.15) - cp * vn).clamp(0.0, m * G * 3.0);
            body_load += load;
            let flat = vp - n * vn;
            let sp = flat.length();
            let ff = (if on_road(p.x, p.z) { 0.85 } else { 0.62 } * load).min(sp * m / 10.0 / dt * 0.3);
            self.push(n * load + if sp > 1e-5 { flat * (-ff / sp) } else { DVec3::ZERO }, p);
        }

        // skirt gap decides how much wind gets underneath
        let (sides, front) = (self.part(Part::Sides), self.part(Part::Front));
        let mut gap = 0.0;
        for k in 0..10 {
            let y = s.skirt.map_or(h.bottom, |(at, slide)| at - slide * if k == 6 || k == 7 { front } else { sides });
            let p = self.to_world(DVec3 { y, ..self.points[k] });
            gap += (p.y - height(p.x, p.z)).clamp(0.0, 0.4) / 10.0;
        }
        self.out.gap = gap;
        self.out.seal = (1.0 - (gap - 0.015) / 0.12).clamp(0.0, 1.0);
        // once the spikes snap, the wind gets under it and it goes
        let loose = self.torn && self.busy();
        if loose { self.out.seal = 0.0; }

        // wind and drag
        let inv = self.q.inverse();
        let rel = self.wind - self.vel;
        let loc = inv * rel;
        let q = 0.5 * RHO * rel.length();
        let air = DVec3::new(q * s.area.x * s.cd.0 * loc.x, q * s.area.y * if loose { 3.2 } else { 0.9 } * loc.y, q * s.area.z * s.cd.1 * loc.z);
        let horiz = loc.x * loc.x + loc.z * loc.z * 0.55;
        let lift = 0.5 * RHO * s.area.y * (0.55 + (s.sealed_lift - 0.55) * self.out.seal) * horiz * if loose { 1.9 } else { 1.0 };
        self.out.side = air.x.hypot(air.z);
        self.out.lift = lift;
        self.push(self.q * air, self.to_world(DVec3::new(0.0, 0.95, 0.1)));
        // lift acts nearer the windward edge, which is what flips cars
        let hl = loc.x.hypot(loc.z).max(1e-9);
        // a tumbling vehicle is lifted, never pressed down
        let way = if loose { DVec3::Y * (1.0 - (self.pos.y - height(self.pos.x, self.pos.z)) / 70.0).max(0.0) } else { self.up() };
        self.push(way * lift, self.to_world(DVec3::new(-loc.x / hl * h.x * 0.4, 0.8, s.com_z - loc.z / hl * h.z * 0.3)));

        // spikes: stiff springs that tear out past their limit
        if self.anchors.is_empty() {
            // without spikes the rubber seal is all it has: once it slides, the seal is gone
            if s.spikes.is_empty() && !self.stage.is_empty() && self.deployed() && self.vel.length() > 1.2 { self.torn = true; }
            self.out.strain = if self.torn { 1.0 } else { 0.0 };
        } else {
            let here = self.to_world(DVec3::ZERO);
            let cap = s.hold * if on_road(here.x, here.z) { 1.0 } else { s.soft };
            let k = cap / 0.035;
            let mut worst: f64 = 0.0;
            for j in 0..self.anchors.len() {
                let a = self.anchors[j];
                let p = self.to_world(a.local);
                let pull = (a.at - p) * k;
                worst = worst.max(pull.length() / cap);
                self.push(pull - self.vel_at(p) * (k * m).sqrt() * 0.25, p);
            }
            self.out.strain = worst;
            if worst > 1.0 { self.anchors.clear(); self.torn = true; }
        }

        // integrate
        self.vel += self.force * (dt / m);
        self.pos += self.vel * dt;
        let (t, mut w, ii) = (inv * self.torque, inv * self.om, self.inertia);
        w.x += (t.x - (ii.z - ii.y) * w.y * w.z) / ii.x * dt;
        w.y += (t.y - (ii.x - ii.z) * w.z * w.x) / ii.y * dt;
        w.z += (t.z - (ii.y - ii.x) * w.x * w.y) / ii.z * dt;
        self.om = self.q * (w * (1.0 - 0.25 * dt)).clamp_length_max(12.0);
        self.q = (DQuat::from_scaled_axis(self.om * dt) * self.q).normalize();

        // readouts
        let o = &mut self.out;
        o.air = total + body_load < m * G * 0.04;
        let hs = self.vel.x.hypot(self.vel.z);
        let moving = if self.want { self.stage.iter().any(|&s| s < 1.0) } else { locked };
        o.state = if (self.q * DVec3::Y).y < 0.5 { State::RolledOver }
            else if o.air { State::Airborne }
            else if locked && hs > 0.25 { State::Sliding }
            else if self.torn && self.want { State::SpikesTorn }
            else if self.stage.iter().all(|&s| s >= 1.0) { State::LockedDown }
            else if locked { if self.want { State::Deploying } else { State::PackingUp } }
            else { State::Driving };
        // pump running: engine held near 2,000 rpm
        let rpm = if locked { if moving { 2000.0 } else { 850.0 } } else { 700.0 + rev * 3200.0 };
        o.rpm += (rpm - o.rpm) * (dt * 6.0).min(1.0);
    }
}

/// Slowly ramps the wind until the vehicle moves 1.5 m, lifts or rolls. Returns the wind it failed at, or None if it held to 320 mph.
pub fn wind_limit(car: &mut Car, dir: DVec3, dt: f64) -> Option<(f64, &'static str)> {
    let start = car.pos;
    let mut mph = 0.0;
    while mph < 320.0 {
        mph += 12.0 * dt;
        car.wind = dir * mph / MPH;
        car.step(dt);
        let moved = (car.pos - start).with_y(0.0).length();
        if car.up().y < 0.6 { return Some((mph, "rolled")); }
        if car.pos.y - start.y > 0.6 { return Some((mph, "lifted")); }
        if moved > 1.5 { return Some((mph, "blown away")); }
    }
    None
}
