//! Turns street plans into pavement you can see: streets, curbs, sidewalks and paint, plus street furniture built from simple solids.
use crate::ground::{GroundMat, GroundReady};
use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}, prelude::*};
use sim::plan::{Mat, Plan, Prop, Rect, Shape, ALL, PLANS, TOWNS};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Everything fixed in one street plan, already merged: pavement per material, painted solids, sign faces, lamps.
pub struct Fixed { pub parts: Vec<(Handle<Mesh>, Any)>, pub pole: Handle<Mesh> }
#[derive(Clone)]
pub enum Any { Pave(Handle<GroundMat>), Plain(Handle<StandardMaterial>) }
#[derive(Resource)]
pub struct Paving { pub plans: Vec<Fixed>, pub paint: Handle<StandardMaterial>, pub signs: Handle<StandardMaterial>, pub names: Handle<StandardMaterial>, pub glow: Handle<StandardMaterial> }

#[derive(Default)]
struct Build { pos: Vec<[f32; 3]>, nor: Vec<[f32; 3]>, uv: Vec<[f32; 2]>, col: Vec<[f32; 4]>, idx: Vec<u32> }
impl Build {
    fn quad(&mut self, p: [Vec3; 4], uv: [[f32; 2]; 4]) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        self.tilted(p, uv, n);
    }
    /// Four corners seen from the side `n` points to, whichever way round they are given.
    fn tilted(&mut self, p: [Vec3; 4], uv: [[f32; 2]; 4], n: Vec3) {
        let turn = ((p[1] - p[0]).cross(p[2] - p[0]) + (p[2] - p[0]).cross(p[3] - p[0])).dot(n) < 0.0;
        let n = n.to_array();
        let b = self.pos.len() as u32;
        for k in 0..4 { self.pos.push(p[k].to_array()); self.nor.push(n); self.uv.push(uv[k]); }
        self.idx.extend(if turn { [b, b + 2, b + 1, b, b + 3, b + 2] } else { [b, b + 1, b + 2, b, b + 2, b + 3] });
    }
    fn flat(&mut self, a: Vec2, b: Vec2, c: Vec2, d: Vec2, y: f32) { self.tilted([a, b, c, d].map(|v| Vec3::new(v.x, y, v.y)), [[0.0; 2]; 4], Vec3::Y); }
    fn side(&mut self, a: Vec2, b: Vec2, y: f32, out: Vec2) { let v = |p: Vec2, y| Vec3::new(p.x, y, p.y); self.tilted([v(b, -0.1), v(b, y), v(a, y), v(a, -0.1)], [[0.0; 2]; 4], v(out, 0.0)); }
    /// Joins two outlines with the same number of points: top face and both edges.
    fn band(&mut self, out: &[Vec2], inn: &[Vec2], y: f32, hole: bool) {
        for k in 0..out.len() {
            let q = (k + 1) % out.len();
            self.flat(out[k], inn[k], inn[q], out[q], y);
            if y > 0.06 { let o = (out[k] - inn[k]).normalize_or_zero(); self.side(out[k], out[q], y, o); if hole { self.side(inn[q], inn[k], y, -o); } }
        }
    }
    fn solid(&mut self, m: Mesh, t: Transform, c: [f32; 3]) {
        let m = m.transformed_by(t);
        let (Some(p), Some(n)) = (m.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()), m.attribute(Mesh::ATTRIBUTE_NORMAL).and_then(|a| a.as_float3())) else { return };
        let b = self.pos.len() as u32;
        self.pos.extend(p); self.nor.extend(n);
        self.uv.extend(p.iter().map(|_| [0.0; 2])); self.col.extend(p.iter().map(|_| [c[0], c[1], c[2], 1.0]));
        self.idx.extend(m.indices().unwrap().iter().map(|i| i as u32 + b));
    }
    fn mesh(self) -> Mesh {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor).with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv).with_inserted_indices(Indices::U32(self.idx));
        if !self.col.is_empty() { m.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.col); }
        m
    }
}
/// Outline of a rounded rectangle, `inset` metres in from the edge. Same order as the ring below, so its top faces up.
fn outline(r: &Rect, c: f32, inset: f32) -> Vec<Vec2> {
    let rad = (c - inset).max(0.0);
    let (hx, hz) = (((r.x1 - r.x0) / 2.0) as f32 - inset - rad, ((r.z1 - r.z0) / 2.0) as f32 - inset - rad);
    let mid = Vec2::new(((r.x0 + r.x1) / 2.0) as f32, ((r.z0 + r.z1) / 2.0) as f32);
    let mut out = vec![];
    for q in 0..4 { for s in 0..=6 {
        let a = (q as f32 + s as f32 / 6.0) * FRAC_PI_2;
        let corner = [Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0)][q];
        out.push(mid + corner * Vec2::new(hx.max(0.0), hz.max(0.0)) + Vec2::new(a.cos(), a.sin()) * rad);
    } }
    out.reverse();
    out
}
fn circle(x: f64, z: f64, r: f64) -> Vec<Vec2> { (0..64).rev().map(|k| Vec2::new(x as f32, z as f32) + Vec2::from_angle(k as f32 / 64.0 * TAU) * r as f32).collect() }
fn pavement(plan: &Plan, mat: Mat) -> Option<Mesh> {
    let mut b = Build::default();
    for s in plan.slabs.iter().filter(|s| s.mat == mat) {
        let y = s.y as f32;
        match &s.shape {
            Shape::Tris(tris, edges) => {
                for t in tris {
                    let n = b.pos.len() as u32;
                    let p = [0, 2, 4].map(|k| Vec2::new(t[k], t[k + 1]));
                    for q in p { b.pos.push([q.x, y, q.y]); b.nor.push([0.0, 1.0, 0.0]); b.uv.push([0.0; 2]); }
                    b.idx.extend(if (p[1] - p[0]).perp_dot(p[2] - p[0]) > 0.0 { [n, n + 2, n + 1] } else { [n, n + 1, n + 2] });
                }
                // the outline runs with the pavement on its left
                for e in edges { let (p, q) = (Vec2::new(e[0], e[1]), Vec2::new(e[2], e[3])); let d = (q - p).normalize_or_zero(); b.side(p, q, y, Vec2::new(d.y, -d.x)); }
            }
            &Shape::Box(r) => {
                let c = [(r.x0, r.z0), (r.x0, r.z1), (r.x1, r.z1), (r.x1, r.z0)].map(|p| Vec2::new(p.0 as f32, p.1 as f32));
                b.flat(c[0], c[1], c[2], c[3], y);
                if y > 0.06 { let m = (c[0] + c[2]) / 2.0; for k in 0..4 { let q = (k + 1) % 4; let d = (c[q] - c[k]).perp().normalize_or_zero(); b.side(c[k], c[q], y, d * (c[k] - m).dot(d).signum()); } }
            }
            &Shape::Band(r, c, a, z) => { let (o, i) = (outline(&r, c as f32, a as f32), outline(&r, c as f32, z as f32)); b.band(&o, &i, y, true); }
            &Shape::Ring(x, z, i, o) => b.band(&circle(x, z, o), &circle(x, z, i), y, i > 0.0),
        }
    }
    (!b.pos.is_empty()).then(|| b.mesh())
}
const STEEL: [f32; 3] = [0.30, 0.31, 0.32];
const WOOD: [f32; 3] = [0.10, 0.065, 0.04];
fn pole(b: &mut Build, at: Transform, r: f32, h: f32, c: [f32; 3]) { b.solid(Cylinder::new(r, h).mesh().resolution(10).build(), at * Transform::from_xyz(0.0, h / 2.0, 0.0), c); }
fn block(b: &mut Build, at: Transform, p: Vec3, size: Vec3, c: [f32; 3]) { b.solid(Cuboid::from_size(size).into(), at * Transform::from_translation(p), c); }
/// Sheet of sign pictures: 4 columns, 26 rows; the last row holds the stop and yield signs.
fn town_uv(n: usize) -> [[f32; 2]; 4] { let (u, v) = ((n % 4) as f32 / 4.0, (n / 4) as f32 / 26.0); [[u, v + 1.0 / 26.0], [u + 0.25, v + 1.0 / 26.0], [u + 0.25, v], [u, v]] }
fn face(b: &mut Build, at: Transform, p: Vec3, w: f32, h: f32, uv: [[f32; 2]; 4]) {
    let c = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(x, y)| at.transform_point(p + Vec3::new(x / 2.0, y / 2.0, 0.0)));
    b.quad(c, uv);
}
fn fixtures(plan: &Plan) -> (Build, Build, Build, Build) {
    let (mut b, mut signs, mut glow, mut red) = (Build::default(), Build::default(), Build::default(), Build::default());
    for s in &plan.props {
        let y = if matches!(s.what, Prop::Lamp | Prop::Stop | Prop::Yield | Prop::Hydrant | Prop::Signal) { sim::plan::ALL.iter().position(|p| std::ptr::eq(p, plan)).map_or(0.0, |_| 0.02) } else { 0.0 };
        let at = Transform::from_xyz(s.x as f32, y, s.z as f32).with_rotation(Quat::from_rotation_y(s.turn as f32));
        match s.what {
            Prop::Lamp => {
                pole(&mut b, at, 0.16, 0.7, STEEL); pole(&mut b, at, 0.075, 8.0, STEEL);
                b.solid(Cylinder::new(0.045, 2.6).mesh().resolution(8).build(), at * Transform::from_xyz(0.0, 8.0, 1.25).with_rotation(Quat::from_rotation_x(FRAC_PI_2 - 0.10)), STEEL);
                block(&mut b, at, Vec3::new(0.0, 8.12, 2.6), Vec3::new(0.3, 0.12, 0.75), [0.12, 0.12, 0.13]);
                glow.solid(Cuboid::new(0.22, 0.03, 0.5).into(), at * Transform::from_xyz(0.0, 8.05, 2.6), [1.0; 3]);
            }
            Prop::Stop | Prop::Yield => {
                pole(&mut b, at, 0.035, 2.75, STEEL);
                let (u, v) = (if s.what == Prop::Stop { 0.0 } else { 0.0625 }, 24.0 / 26.0);
                face(&mut signs, at, Vec3::new(0.0, 2.45, 0.045), 0.76, 0.76, [[u, v + 1.0 / 26.0], [u + 0.0625, v + 1.0 / 26.0], [u + 0.0625, v], [u, v]]);
                block(&mut b, at, Vec3::new(0.0, 2.45, 0.03), Vec3::new(0.30, 0.42, 0.012), STEEL);
            }
            Prop::Signal => {
                pole(&mut b, at, 0.13, 7.0, STEEL);
                b.solid(Cylinder::new(0.07, 7.6).mesh().resolution(8).build(), at * Transform::from_xyz(-3.8, 6.5, 0.0).with_rotation(Quat::from_rotation_z(FRAC_PI_2)), STEEL);
                for x in [-6.6, -3.6] {
                    block(&mut b, at, Vec3::new(x, 6.45, 0.12), Vec3::new(0.62, 1.40, 0.04), [0.01, 0.01, 0.01]);
                    block(&mut b, at, Vec3::new(x, 6.45, 0.24), Vec3::new(0.36, 1.1, 0.22), [0.35, 0.22, 0.01]);
                    let up = s.turn.sin().abs() < 0.5;
                    for (k, c) in [[0.10, 0.01, 0.01], [0.10, 0.06, 0.0], [0.0, 0.08, 0.03]].into_iter().enumerate() {
                        let t = at * Transform::from_xyz(x, 6.81 - k as f32 * 0.36, 0.36).with_rotation(Quat::from_rotation_x(FRAC_PI_2));
                        let lit = if up { k == 2 } else { k == 0 };
                        let m = Cylinder::new(0.13, 0.03).mesh().resolution(16).build();
                        if lit { red.solid(m, t, if up { [0.05, 1.0, 0.45] } else { [1.0, 0.05, 0.03] }); } else { b.solid(m, t, c); }
                    }
                }
            }
            Prop::Hydrant => { let c = [0.50, 0.03, 0.02]; pole(&mut b, at, 0.12, 0.7, c); b.solid(Sphere::new(0.13).into(), at * Transform::from_xyz(0.0, 0.72, 0.0), c); block(&mut b, at, Vec3::new(0.0, 0.48, 0.0), Vec3::new(0.42, 0.13, 0.13), c); }
            Prop::WaterTower => {
                let white = [0.62, 0.65, 0.66];
                for k in 0..6 {
                    let a = k as f32 / 6.0 * TAU;
                    let (lo, hi) = (Vec3::new(a.cos() * 5.0, 0.0, a.sin() * 5.0), Vec3::new(a.cos() * 4.0, 27.0, a.sin() * 4.0));
                    b.solid(Cylinder::new(0.26, lo.distance(hi)).mesh().resolution(10).build(), at * Transform::from_translation((lo + hi) / 2.0).with_rotation(Quat::from_rotation_arc(Vec3::Y, (hi - lo).normalize())), white);
                    for h in [9.0, 18.0] {
                        let r = 5.0 - h / 27.0; let q = a + TAU / 6.0;
                        let (p, n) = (Vec3::new(a.cos() * r, h, a.sin() * r), Vec3::new(q.cos() * r, h, q.sin() * r));
                        b.solid(Cylinder::new(0.09, p.distance(n)).mesh().resolution(6).build(), at * Transform::from_translation((p + n) / 2.0).with_rotation(Quat::from_rotation_arc(Vec3::Y, (n - p).normalize())), white);
                    }
                }
                pole(&mut b, at, 0.7, 27.0, white);
                b.solid(Cylinder::new(5.6, 5.4).mesh().resolution(48).build(), at * Transform::from_xyz(0.0, 30.2, 0.0), white);
                b.solid(Sphere::new(5.6).mesh().uv(48, 24), at * Transform::from_xyz(0.0, 32.9, 0.0).with_scale(Vec3::new(1.0, 0.42, 1.0)), white);
                b.solid(Sphere::new(5.6).mesh().uv(48, 24), at * Transform::from_xyz(0.0, 27.5, 0.0).with_scale(Vec3::new(1.0, 0.36, 1.0)), white);
                b.solid(Torus::new(5.5, 6.3).mesh().build(), at * Transform::from_xyz(0.0, 27.6, 0.0).with_scale(Vec3::new(1.0, 0.25, 1.0)), STEEL);
            }
            Prop::Elevator => {
                let c = [0.55, 0.54, 0.50];
                for i in 0..6 { for j in 0..2 { b.solid(Cylinder::new(3.9, 30.0).mesh().resolution(28).build(), at * Transform::from_xyz(-3.8 + j as f32 * 7.6, 15.0, -19.0 + i as f32 * 7.6), c); } }
                block(&mut b, at, Vec3::new(0.0, 32.0, 0.0), Vec3::new(8.0, 4.0, 45.0), c); block(&mut b, at, Vec3::new(0.0, 38.0, 14.0), Vec3::new(9.0, 9.0, 11.0), c);
                block(&mut b, at, Vec3::new(-11.0, 4.0, 2.0), Vec3::new(8.0, 8.0, 16.0), [0.42, 0.43, 0.44]);
            }
            Prop::TownSign => { for x in [-1.2, 1.2] { pole(&mut b, at * Transform::from_xyz(x, 0.0, 0.0), 0.05, 2.6, STEEL); } block(&mut b, at, Vec3::new(0.0, 2.15, 0.06), Vec3::new(3.6, 0.9, 0.03), STEEL); }
            Prop::Tree | Prop::Car | Prop::Pole => {}
        }
    }
    (b, signs, glow, red)
}
/// Wooden power pole and its wires to the next one, 36 m along +z.
fn power() -> Mesh {
    let mut b = Build::default();
    let at = Transform::IDENTITY;
    pole(&mut b, at, 0.15, 10.5, WOOD); block(&mut b, at, Vec3::new(0.0, 9.7, 0.0), Vec3::new(2.5, 0.12, 0.10), WOOD);
    b.solid(Cylinder::new(0.24, 0.8).mesh().resolution(14).build(), at * Transform::from_xyz(0.36, 8.5, 0.0), [0.32, 0.34, 0.35]);
    for x in [-1.1, 0.0, 1.1] {
        b.solid(Cylinder::new(0.05, 0.22).mesh().resolution(8).build(), at * Transform::from_xyz(x, 9.87, 0.0), [0.25, 0.12, 0.08]);
        let p = |k: i32| { let t = k as f32 / 8.0; Vec3::new(x, 9.98 - 3.0 * t * (1.0 - t), 36.0 * t) };
        for k in 0..8 { let (a, c) = (p(k), p(k + 1)); b.solid(Cylinder::new(0.014, a.distance(c)).mesh().resolution(4).build(), Transform::from_translation((a + c) / 2.0).with_rotation(Quat::from_rotation_arc(Vec3::Y, (c - a).normalize())), [0.012; 3]); }
    }
    b.mesh()
}
/// Signs and water tower lettering for one town.
pub fn lettering(plan: usize, town: usize) -> (Mesh, Mesh) {
    let (mut signs, mut tank) = (Build::default(), Build::default());
    for s in &ALL[plan].props {
        let at = Transform::from_xyz(s.x as f32, 0.0, s.z as f32).with_rotation(Quat::from_rotation_y(s.turn as f32));
        match s.what {
            Prop::TownSign => face(&mut signs, at, Vec3::new(0.0, 2.15, 0.09), 3.6, 0.9, town_uv(town)),
            Prop::WaterTower => for start in [0.0, PI] {
                let [[u0, v0], .., [_, v1]] = town_uv(town);
                let step = |k: i32| { let a = start + (k as f32 / 16.0 - 0.5) * 1.9; Vec3::new(a.sin() * 5.63, 0.0, a.cos() * 5.63) };
                for k in 0..16 {
                    let (p, q, a, b) = (step(k), step(k + 1), u0 + 0.25 * k as f32 / 16.0, u0 + 0.25 * (k + 1) as f32 / 16.0);
                    tank.quad([at * (p + Vec3::Y * 29.0), at * (q + Vec3::Y * 29.0), at * (q + Vec3::Y * 31.7), at * (p + Vec3::Y * 31.7)], [[a, v0], [b, v0], [b, v1], [a, v1]]);
                }
            },
            _ => {}
        }
    }
    (signs.mesh(), tank.mesh())
}
pub fn plugin(app: &mut App) { app.add_systems(Update, make.run_if(resource_exists::<GroundReady>.and_then(not(resource_exists::<Paving>)))); }
fn make(mut commands: Commands, ground: Res<GroundReady>, server: Res<AssetServer>, mut grounds: ResMut<Assets<GroundMat>>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    debug_assert_eq!(TOWNS.len(), 96);
    let kinds = [Mat::Asphalt, Mat::Lot, Mat::Concrete, Mat::Curb, Mat::White, Mat::Yellow, Mat::Rail, Mat::Gravel];
    let pave = kinds.map(|k| { let mut m = grounds.get(&ground.0).unwrap().clone(); m.extension.look.y = 1.0 + k as u8 as f32; grounds.add(m) });
    let paint = mats.add(StandardMaterial { perceptual_roughness: 0.6, metallic: 0.1, ..default() });
    let picture = |mats: &mut Assets<StandardMaterial>, f: &str| mats.add(StandardMaterial { base_color_texture: Some(server.load(f.to_string())), alpha_mode: AlphaMode::Mask(0.5), perceptual_roughness: 0.45, ..default() });
    let (signs, names) = (picture(&mut mats, "world/signs.png"), picture(&mut mats, "world/tower.png"));
    let glow = mats.add(StandardMaterial { emissive: LinearRgba::rgb(0.6, 0.55, 0.45), ..default() });
    let red = mats.add(StandardMaterial { emissive: LinearRgba::rgb(2.0, 2.0, 2.0), ..default() });
    let pole = meshes.add(power());
    let plans = (0..PLANS).map(|k| {
        let plan = &ALL[k];
        let mut parts: Vec<_> = kinds.iter().zip(&pave).filter_map(|(m, h)| Some((meshes.add(pavement(plan, *m)?), Any::Pave(h.clone())))).collect();
        let (b, s, g, r) = fixtures(plan);
        for (b, m) in [(b, &paint), (s, &signs), (g, &glow), (r, &red)] { if !b.pos.is_empty() { parts.push((meshes.add(b.mesh()), Any::Plain(m.clone()))); } }
        Fixed { parts, pole: pole.clone() }
    }).collect();
    commands.insert_resource(Paving { glow: glow.clone(), plans, paint, signs, names });
}
