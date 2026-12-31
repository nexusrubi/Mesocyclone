// Loads one vehicle and moves its wheels, skirts and spikes to match the physics.
import * as T from 'three'; import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js'; import { VEHICLES } from '../vehicles.js'; import { makeRam } from '../rams.js';
const L = new GLTFLoader(), V = (...a) => new T.Vector3(...a), steel = new T.MeshStandardMaterial({ color: 0x8d959b, metalness: .7, roughness: .38 });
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
const cache = {};
export function loadCar(id, onProgress) { return cache[id] ??= build(id, onProgress).catch(e => { delete cache[id]; throw e; }); }
async function build(id, onProgress) {
  const S = VEHICLES[id], root = new T.Group(), file = (await L.loadAsync(new URL('../models/' + S.model, import.meta.url).href, e => onProgress?.(e.total ? e.loaded / e.total : 0))).scene; let wheels, blades; const skirts = [];
  if (id === 'meso') { const p = pickup(); file.rotation.y = Math.PI / 2; const b = new T.Box3().setFromObject(file), c = b.getCenter(V()); file.position.set(-c.x, .55 - b.min.y, -c.z); root.add(p.g, file); wheels = p.wheels; }
  else { root.add(file); const nodes = []; file.traverse(o => { if (/^Wheel/.test(o.name) && !/^Wheel/.test(o.parent.name)) nodes.push(o); const a = S.parts?.[o.name]; if (a) skirts.push([o, o.position.clone(), a[0], V(...a[1]), a[2]]); if (o.name === 'Wind_blades') blades = o; }); wheels = S.wheels.map(p => nodes.reduce((a, n) => n.position.distanceTo(V(...p)) < a.position.distanceTo(V(...p)) ? n : a)); }
  root.traverse(o => { if (o.isMesh) { o.castShadow = o.receiveShadow = true; o.material.side = T.DoubleSide; } });
  const spikes = S.spikes.map(k => { if (k.node) { const o = root.getObjectByName(k.node), at = o.position.clone(), rod = new T.Mesh(new T.CylinderGeometry(k.r, k.r, 1, 18).translate(0, .5, 0), steel); rod.castShadow = true; rod.quaternion.setFromUnitVectors(V(0, 1, 0), V(...k.dir).negate().normalize()); o.parent.add(rod); return { k, g: o, at, rod, d: V(...k.dir).normalize() }; } if (k.ram) { const g = makeRam(k); root.add(g); return { k, g }; } const r = .042, g = new T.Group(), rod = new T.Mesh(new T.CylinderGeometry(r, r, 1, 16).translate(0, .5, 0), steel), tip = new T.Mesh(new T.ConeGeometry(r, r * 4.5, 16).rotateX(Math.PI).translate(0, r * 2.25, 0), steel); g.add(rod, tip); g.quaternion.setFromUnitVectors(V(0, -1, 0), V(...k.dir)); rod.castShadow = true; rod.position.y = r * 4.5; root.add(g); return { k, g, rod }; });
  const base = wheels.map(w => w.quaternion.clone()), home = wheels.map(w => w.position.clone()), e = new T.Euler(), q = new T.Quaternion(), com = V();
  const pose = c => {
    root.quaternion.copy(c.q); root.position.copy(c.pos).sub(com.copy(c.com).applyQuaternion(c.q));
    wheels.forEach((w, i) => { const f = c.wheels[i]; w.position.y = home[i].y - T.MathUtils.clamp(f.h, -.16, S.lift + .16); w.quaternion.setFromEuler(e.set(f.spin, S.wheels[i][2] > 0 ? c.steer : 0, 0, 'YXZ')).multiply(base[i]); });
    for (const [o, at, st, way, side] of skirts) { let v = c.stage[st] ?? 0; if (side && c.lead) v = T.MathUtils.clamp(side === c.lead ? v * 1.3 : v * 1.3 - .3, 0, 1); o.position.copy(at).addScaledVector(way, v * v * (2.2 - 1.2 * v)); }   // heavy flaps: slow start, hard stop
    if (blades) blades.rotation.z = c.t * Math.min(40, 2 + Math.hypot(c.wind.x, c.wind.z));
    for (const k of spikes) { const v = c.stage[k.k.stage ?? 'spikes'] ?? 0; if (k.k.node) { const x = k.k.len * v * v * (3 - 2 * v); k.g.position.copy(k.at).addScaledVector(k.d, x); k.rod.visible = x > .1; k.rod.scale.y = x; k.rod.position.copy(k.g.position).addScaledVector(k.d, -.6); continue; } if (k.k.ram) { k.g.userData.set(v); continue; } const x = k.k.len * T.MathUtils.smootherstep(v, .15, 1); k.g.visible = x > .02; k.g.position.set(...k.k.p).addScaledVector(com.set(...k.k.dir), x); k.rod.scale.y = Math.max(.01, x - .09); }
  };
  return { root, pose, S };
}
