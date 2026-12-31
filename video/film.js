import { makeRam } from '../rams.js';
import * as T from 'three'; import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { Vehicle, MPH } from '../sim.js'; import { VEHICLES } from '../vehicles.js'; import { height } from '../terrain.js'; import { makeWorld } from './world.js';
export const FPS = 24; const DT = 1 / 120, V = (x, y, z) => new T.Vector3(x, y, z), mix = T.MathUtils.lerp, ss = T.MathUtils.smoothstep;
// Shots. wind = mph over time, blowing from the camera side. cam returns [eye, target, fov].
const arrive = (t, c) => { c.input.brake = t > 1 ? .55 : 0; };
const SHOTS = [
  { id: 'd1', dur: 11, v0: 17, z0: -48, drive: arrive, deploy: 4, wind: t => 25 + 205 * ss(t, 7, 10.4), tor: [-420, 90],
    cam: (t, c) => t < 4 ? [V(5.2, .75, mix(9, 7, t / 4)), V(0, 1, c.z + 1), 16 + 26 * ss(t, 0, 3.4)] : t < 7.4 ? [V(4.6, .5, c.z + 4.4 - (t - 4) * .2), V(.9, .45, c.z + 1), 34] : [V(8.5, 1.7, 7), V(c.x * .7, .9, c.z), 44] },
  { id: 'd2', dur: 9.5, v0: 15, z0: -40, drive: arrive, deploy: 3.4, wind: t => 30 + 165 * ss(t, 7, 9), tor: [-380, 60], cut: [.8, 3.2],
    cam: (t, c) => t < 3.2 ? [V(-4.8, 1, 8.5), V(0, 1, c.z), 17 + 28 * ss(t, 0, 3)] : t < 6.9 ? [V(4.3, .55, c.z + 3.3 - (t - 3.2) * .1), V(.8, .1, c.z + 1.9), 36] : [V(8.4, 1.1, c.z + 1.5), V(.5, .5, c.z + .2), 42] },
  { id: 'd3', dur: 9.5, v0: 16, z0: -44, drive: arrive, deploy: 3.6, wind: t => 30 + 180 * ss(t, 7, 9), tor: [-340, 110], cut: [.9, 3.4],
    cam: (t, c) => t < 3.4 ? [V(5, .55, 7.5), V(0, 1.1, c.z), 15 + 25 * ss(t, 0, 3.1)] : t < 6.9 ? [V(4.5, .6, c.z + 4 - (t - 3.4) * .1), V(.9, .08, c.z + 2.3), 36] : [V(8.8, 1.2, c.z + 2.2), V(.5, .5, c.z + .3), 43] },
  { id: 'tiv2', dur: 13, v0: 15, z0: -40, drive: arrive, deploy: 3.5, wind: t => 30 + 155 * ss(t, 10.4, 12.6), tor: [-300, 80], cut: [1.36, 8],
    cam: (t, c) => t < 3.4 ? [V(5.4, 1, 8), V(0, 1.3, c.z), 17 + 27 * ss(t, 0, 3)] : t < 8 ? [V(5.2, .9, c.z + 5.6 - (t - 3.4) * .25), V(.8, .75, c.z + 1), 38] : [V(9.4 - (t - 8) * .1, 1, c.z + 2.2), V(1, .3, c.z + .1), 41] },
  { id: 'meso', dur: 8, v0: 18, z0: -53, drive: (t, c) => { if (t < 6) arrive(t, c); else { c.input.brake = 0; c.input.gas = 1; } }, deploy: 4, pack: 5.7, wind: t => 35 + 20 * ss(t, 3, 5) + 6 * Math.sin(t * 2), tor: [-330, 40],
    cam: (t, c) => [V(6.2, 2.1, 7.5), V(0, 1.6, c.z + 1), 18 + 28 * ss(t, 0, 3.4)] },
  { id: 'tiv2', dur: 10, title: 'Intercept', parked: true, wind: t => 45 + 140 * ss(t, 1, 7), torPath: t => [mix(-520, -262, ss(t, 0, 8)), mix(-110, 20, t / 10)], dust: t => .85 * ss(t, 4, 8.5),
    cam: (t, c) => [V(9 - t * .25, 1.5 + t * .03, 6.5 - t * .5), V(-1, 2.2, -.5), 52] },
];
let acc = 0; for (const s of SHOTS) { s.t0 = acc; acc += s.dur; } export const TOTAL = acc;
const R = new T.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true }); R.setSize(1280, 720); R.shadowMap.enabled = true; R.shadowMap.type = T.PCFSoftShadowMap; R.toneMapping = T.ACESFilmicToneMapping; R.toneMappingExposure = 1.05; document.body.prepend(R.domElement);
const scene = new T.Scene(), cam = new T.PerspectiveCamera(45, 1280 / 720, .05, 9000), world = makeWorld(scene);
{ const e = new T.Scene(), k = world.sky.clone(); e.add(k); world.U.time.value = 3; scene.environment = new T.PMREMGenerator(R).fromScene(e, 0, 1, 9000).texture; scene.environmentIntensity = .5; }
const L = new GLTFLoader(), steel = new T.MeshStandardMaterial({ color: 0x8d959b, metalness: .7, roughness: .38 });
function pickup() {
  const g = new T.Group(), paint = new T.MeshPhysicalMaterial({ color: 0x5f7484, roughness: .4, clearcoat: .6 }), dark = new T.MeshStandardMaterial({ color: 0x14171a, roughness: .5 }), glass = new T.MeshStandardMaterial({ color: 0x0c1216, roughness: .08, metalness: .4 });
  const ex = (pts, w, mat) => { const s = new T.Shape(pts.map(p => new T.Vector2(...p))); for (const z of [1.85, -1.75]) if (mat === paint && w > 1.7) { const h = new T.Path(); h.absarc(z, .42, .5, 0, 7); s.holes.push(h); } const m = new T.Mesh(new T.ExtrudeGeometry(s, { depth: w - .1, bevelSize: .05, bevelThickness: .05, bevelSegments: 3 }).translate(0, 0, -w / 2 + .05).rotateY(-Math.PI / 2), mat); g.add(m); };
  ex([[-2.8, .5], [-2.8, 1.12], [-.75, 1.12], [1.35, 1.12], [2.72, 1.0], [2.85, .8], [2.82, .38], [2.42, .38], [1.28, .38], [-1.18, .38], [-2.32, .38]], 1.86, paint);
  ex([[-.75, 1.1], [-.62, 1.8], [.55, 1.82], [1.4, 1.1]], 1.6, paint); ex([[-.55, 1.2], [-.48, 1.7], [.5, 1.72], [1.12, 1.2]], 1.66, glass);
  const ws = new T.Mesh(new T.PlaneGeometry(1.4, .92), glass); ws.position.set(0, 1.49, 1.045); ws.rotation.x = -.87; g.add(ws);
  for (const s of [1, -1]) { const l = new T.Mesh(new T.BoxGeometry(.38, .16, .06), new T.MeshStandardMaterial({ color: 0xffffff, emissive: 0xfff2d0, emissiveIntensity: 1.6 })); l.position.set(s * .68, .86, 2.86); g.add(l); }
  const gr = new T.Mesh(new T.BoxGeometry(.9, .3, .06), dark); gr.position.set(0, .8, 2.88); g.add(gr); const bp = new T.Mesh(new T.BoxGeometry(1.86, .16, .16), dark); bp.position.set(0, .48, 2.87); g.add(bp, Object.assign(bp.clone(), {})); g.children.at(-1).position.z = -2.85;
  const wheels = VEHICLES.meso.wheels.map(p => { const w = new T.Group(), t = new T.Mesh(new T.TorusGeometry(.29, .115, 14, 36).rotateY(Math.PI / 2).scale(1.15, 1, 1), new T.MeshStandardMaterial({ color: 0x111214, roughness: .9 })), r = new T.Mesh(new T.CylinderGeometry(.2, .2, .2, 8).rotateZ(Math.PI / 2), steel); w.add(t, r); w.position.set(...p); g.add(w); return w; });
  return { g, wheels };
}
const cars = {};
for (const id in VEHICLES) {
  const S = VEHICLES[id], root = new T.Group(), file = (await L.loadAsync('../models/' + S.model)).scene; let wheels; const skirts = [];
  if (id === 'meso') { const p = pickup(); file.rotation.y = Math.PI / 2; const b = new T.Box3().setFromObject(file), c = b.getCenter(V(0, 0, 0)); file.position.set(-c.x, .55 - b.min.y, -c.z); root.add(p.g, file); wheels = p.wheels; }
  else { root.add(file); const nodes = []; file.traverse(o => { if (/^Wheel/.test(o.name) && !/^Wheel/.test(o.parent.name)) nodes.push(o); if (o.userData.slide) skirts.push([o, o.position.clone(), V(...o.userData.slide)]); }); wheels = S.wheels.map(p => nodes.reduce((a, n) => n.position.distanceTo(V(...p)) < a.position.distanceTo(V(...p)) ? n : a)); }
  root.traverse(o => { if (o.isMesh) { o.castShadow = o.receiveShadow = true; o.material.side = T.DoubleSide; } });
  const spikes = S.spikes.map(k => { if (k.ram) { const g = makeRam(k), own = k.node && file.getObjectByName(k.node); if (own) own.visible = false; root.add(g); return { k, g, ram: true }; } const r = S.visibleR ?? (k.visible ? .05 : .042), g = new T.Group(), rod = new T.Mesh(new T.CylinderGeometry(r, r, 1, 16).translate(0, .5, 0), steel), tip = new T.Mesh(new T.ConeGeometry(r, r * 4.5, 16).rotateX(Math.PI).translate(0, r * 2.25, 0), steel); g.add(rod, tip); g.quaternion.setFromUnitVectors(V(0, -1, 0), V(...k.dir)); root.add(g); rod.castShadow = true; const own = k.node && file.getObjectByName(k.node); if (own) tip.visible = false; return { k, g, rod, r, own, home: own?.position.clone() }; });
  root.visible = false; scene.add(root); cars[id] = { root, wheels, base: wheels.map(w => w.quaternion.clone()), basePos: wheels.map(w => w.position.clone()), skirts, spikes };
}
// dust puffs
const dc = document.createElement('canvas'); dc.width = dc.height = 128; { const x = dc.getContext('2d'); for (let i = 0; i < 26; i++) { const a = i * 2.4, r = 30 * Math.sqrt(i / 26), g = x.createRadialGradient(64 + Math.cos(a) * r, 64 + Math.sin(a) * r, 0, 64 + Math.cos(a) * r, 64 + Math.sin(a) * r, 30); g.addColorStop(0, 'rgba(255,255,255,.13)'); g.addColorStop(1, 'rgba(255,255,255,0)'); x.fillStyle = g; x.fillRect(0, 0, 128, 128); } }
const dt_ = new T.CanvasTexture(dc), puffs = [...Array(150)].map(() => { const s = new T.Sprite(new T.SpriteMaterial({ map: dt_, color: 0x8d7f68, transparent: true, depthWrite: false, opacity: 0 })); s.visible = false; scene.add(s); return { s, life: 9, v: V(0, 0, 0), max: 1 }; });
let pi = 0; const puff = (x, y, z, vx, vy, vz, size, max = 1.4) => { const p = puffs[pi++ % puffs.length]; p.s.position.set(x, y, z); p.v.set(vx, vy, vz); p.life = 0; p.max = max; p.size = size; };
const rng = (() => { let a = 7; return () => (a = (a * 16807) % 2147483647) / 2147483647; })();
// run the whole film's physics once, storing every frame, so any frame can be drawn on its own
const frames = [], events = [];
for (const s of SHOTS) {
  const c = new Vehicle(VEHICLES[s.id], 0, 40 + (s.z0 ?? 0)); c.vel.z = s.v0 ?? 0;
  if (s.parked) { for (let i = 0; i < 240; i++) c.step(DT); c.toggleDeploy(); for (let i = 0; i < 1400; i++) c.step(DT); }
  let asked = s.parked, packed = false; const last = {};
  for (let f = 0; f < Math.round(s.dur * FPS); f++) {
    const t = f / FPS, T0 = s.t0 + t;
    for (let i = 0; i < 120 / FPS; i++) {
      s.drive?.(t, c); if (!asked && t >= s.deploy) { const e = c.toggleDeploy(); asked = !e; } if (s.pack && !packed && t >= s.pack) { c.toggleDeploy(); packed = true; }
      const w = s.wind(t); c.wind.set(-w / MPH * (s.deploy && t < s.deploy ? .4 : 1), 0, 0); c.step(DT);
      for (const k in c.stage) { const a = last[k] ?? (s.parked ? 1 : 0), b = c.stage[k]; if (a === 0 && b > 0) events.push({ t: T0, k: k + '_start', id: s.id }); if (a < 1 && b === 1) events.push({ t: T0, k: k + '_end', id: s.id }); last[k] = b; }
    }
    frames.push({ s, t, pos: c.pos.clone(), q: c.q.clone(), stage: { ...c.stage }, wheels: c.wheels.map(w => [w.h, w.spin]), steer: c.steer, wind: s.wind(t), state: c.out.state, rpm: c.out.rpm, gas: c.input.gas, speed: c.vel.length(), com: c.com });
  }
}
const $ = q => document.querySelector(q); let prev = -1;
window.draw = n => {
  const f = frames[n], s = f.s, S = VEHICLES[s.id], C = cars[s.id], T0 = s.t0 + f.t; for (const k in cars) cars[k].root.visible = cars[k] === C;
  C.root.quaternion.copy(f.q); C.root.position.copy(f.pos).sub(f.com.clone().applyQuaternion(f.q));
  C.wheels.forEach((w, i) => { const [h, spin] = f.wheels[i]; w.position.y = C.basePos[i].y - T.MathUtils.clamp(h, -.3, S.lift + .15); w.quaternion.setFromEuler(new T.Euler(spin, S.wheels[i][2] > 0 ? f.steer : 0, 0, 'YXZ')).multiply(C.base[i]); });
  for (const [o, at, way] of C.skirts) o.position.copy(at).addScaledVector(way, ss(f.stage.skirt ?? 0, 0, 1));
  for (const k of C.spikes) { if (k.ram) { k.g.userData.set(f.stage.spikes); continue; } const e = k.k.len * T.MathUtils.smootherstep(f.stage.spikes, .15, 1); k.g.visible = e > .02 || !!k.own; if (k.own) k.own.position.copy(k.home).addScaledVector(V(...k.k.dir), e + .04); k.g.position.set(...k.k.p).addScaledVector(V(...k.k.dir), e); const base = k.own ? .3 : k.r * 4.5; k.rod.position.y = base; k.rod.scale.y = Math.max(.01, e - base + .1); }
  const o = C.root.position, wind = f.wind, dust = s.dust?.(f.t) ?? 0, on = s.cut && f.t >= s.cut[1];
  world.cut(!!on, s.cut?.[0], o.z); world.update(T0, 1 / FPS, V(o.x, 0, o.z), wind, dust);
  const tp = s.torPath?.(f.t) ?? [s.tor[0] + f.t * 6, s.tor[1] - f.t * 9 - 60]; world.tornado.position.set(tp[0], 0, tp[1] + 40);
  // dust from tires, body landing, spikes and wind
  if (prev !== n - 1) for (const p of puffs) p.life = 9;
  if (n > 0) { const g = frames[n - 1]; if (g.s === s) for (const k in f.stage) { if (k === 'record') continue; const land = k === 'lower' ? S.skirt ? 9 : .72 : k === 'skirt' ? .9 : .55; if (g.stage[k] < land && f.stage[k] >= land) for (let i = 0; i < 22; i++) { const a = rng() * 6.28, x = Math.cos(a) * S.hull.x * 1.15, z = Math.sin(a) * S.hull.z; if (k === 'spikes') { const q = S.spikes[i % 4].p; puff(o.x + q[0] * 1.1, .1, o.z + q[2], rng() - .5, .9 + rng(), rng() - .5, .35, .9); } else puff(o.x + x, .08, o.z + z, x * 1.3, .3 + rng() * .4, z * .4, .6, 1.3); } } }
  if (f.state === 'Sliding') for (let i = 0; i < 3; i++) puff(o.x + S.hull.x, .1, o.z + (rng() - .5) * 5, 1, .5, 0, .6, 1);
  for (const p of puffs) { p.life += 1 / FPS; const a = p.life / p.max; p.s.visible = a < 1; if (a >= 1) continue; p.v.x += (-wind / MPH * .25 - p.v.x) / FPS * 1.2; p.s.position.addScaledVector(p.v, 1 / FPS); p.s.scale.setScalar(p.size * (1 + a * 3)); p.s.material.opacity = .5 * (1 - a) * Math.min(1, a * 8); }
  const [e, at, fov] = s.cam(f.t, V(o.x, 0, o.z - 40)), sh = Math.max(0, wind - 60) / 150 * .03 + dust * .02; e.z += 40; at.z += 40; e.y += on ? 0 : height(e.x, e.z);
  cam.position.copy(e).add(V(Math.sin(T0 * 31) * sh, Math.sin(T0 * 37 + 1) * sh, Math.sin(T0 * 29 + 2) * sh)); cam.lookAt(at.add(V(0, Math.sin(T0 * 23) * sh * 1.5, Math.sin(T0 * 27) * sh * 1.5))); cam.fov = fov; cam.updateProjectionMatrix();
  R.render(scene, cam);
  const act = S.stages.filter(([k]) => f.stage[k] > 0).at(-1), depth = { d2: '4 to 5 inches into the pavement', d3: 'Hydraulic spikes in', tiv2: 'Locked into the ground' }[s.id];
  let line = S.base; if (act && !s.parked) line = act[1] + (act[0] === 'spikes' ? ': ' + depth.toLowerCase() : ''); if (f.state === 'Sliding') line = 'No spikes, so it slides'; else if (s.parked) line = 'Spikes in, skirts down'; else if (f.t > s.dur - 2.2 && f.state === 'Locked down' && s.id !== 'meso') line = 'Locked down and holding'; if (s.id === 'meso' && s.pack && f.t > s.pack) line = 'No armor, so it leaves';
  $('#cap b').textContent = s.title ?? S.name; $('#cap span').textContent = line; $('#w b').textContent = Math.round(wind);
  $('#f').style.opacity = Math.max(1 - f.t / .3, (f.t - s.dur + .3) / .3, 0); prev = n; return true;
};
window.film = { n: frames.length, FPS, events, track: frames.map(f => ({ rpm: f.rpm, gas: f.gas, speed: f.speed, wind: f.wind, id: f.s.id, shot: SHOTS.indexOf(f.s), state: f.state, parked: !!f.s.parked, dust: f.s.dust?.(f.t) ?? 0 })), shots: SHOTS.map(s => [s.id, s.t0, s.dur]) };
document.title = 'ready';
