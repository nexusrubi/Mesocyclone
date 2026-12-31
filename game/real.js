// Detailed buildings, trees and trucks near you. Farther away, the light versions from town.js stand in.
import * as T from 'three'; import { toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js'; import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
// size: [width, height, depth] in metres after turning, max shown at once, how close, tint = which materials take the house color
const M = { house1: { fit: 19, n: 16, far: 170, tint: /Plaster/i }, house2: { fit: 17, n: 14, far: 170, tint: /siding$/i }, house3: { fit: 15, n: 16, far: 160, tint: /Synthetic|plywood/i }, barn1: { fit: 12.5, turn: Math.PI, n: 5, far: 230 }, farm1: { fit: 18, n: 5, far: 230 }, brick: { fit: 11, h: 8.6, d: 14.5, turn: -Math.PI / 2, n: 18, far: 170 }, gas: { fit: 30, n: 2, far: 230 }, oaks2: { h: 9.5, n: 30, far: 95, color: 0x8fae62 }, silverado: { d: 5.9, n: 3, far: 80, paint: /Body_paint/ }, xt6: { d: 5.05, n: 3, far: 80, paint: /Paint_Color/ }, nissanz: { d: 4.4, n: 2, far: 80 }, elantra: { d: 4.7, n: 3, far: 80 }, cybertruck: { d: 5.7, n: 2, far: 80 } }, METAL = new Set(['silverado', 'xt6', 'nissanz', 'elantra', 'cybertruck']);
export function makeReal(scene) {
  const L = new GLTFLoader(), kinds = {}, slots = []; let wait = 0;
  const m = new T.Matrix4(), q = new T.Quaternion(), Y = new T.Vector3(0, 1, 0), P = new T.Vector3(), S = new T.Vector3(1, 1, 1), zero = new T.Matrix4().makeScale(0, 0, 0), C = new T.Color();
  for (const [k, o] of Object.entries(M)) L.loadAsync(new URL(`../models/world/${k}.glb`, import.meta.url).href).then(({ scene: g }) => {
    g.rotation.y = o.turn || 0; g.updateMatrixWorld(true); const b = new T.Box3().setFromObject(g), z = b.getSize(new T.Vector3()), s = o.fit ? o.fit / z.x : o.d ? o.d / z.z : o.h / z.y, fix = new T.Matrix4().makeScale(s, o.fit && o.h ? o.h / z.y : s, o.fit && o.d ? o.d / z.z : s).multiply(new T.Matrix4().makeTranslation(-(b.min.x + b.max.x) / 2, -b.min.y, -(b.min.z + b.max.z) / 2)); const list = [];
    g.traverse(x => { if (!x.isMesh) return; let geo = x.geometry.clone().applyMatrix4(x.matrixWorld).applyMatrix4(fix), mat = x.material; if (METAL.has(k)) { geo = toCreasedNormals(geo, .6); mat.flatShading = false; if (o.paint?.test(mat.name)) { mat.map = null; mat.color.set(0xffffff); mat.roughness = .28; } } mat.side = T.DoubleSide; if (mat.map) mat.map.anisotropy = 4; if (mat.transparent) { mat.transparent = false; mat.alphaTest = .5; mat.depthWrite = true; } if (o.color) mat.color.multiply(C.set(o.color)); if (METAL.has(k)) mat.envMapIntensity = 1.2; else mat.metalness = Math.min(mat.metalness, .1);
      const i = new T.InstancedMesh(geo, mat, o.n); i.frustumCulled = false; i.count = 0; i.castShadow = i.receiveShadow = true; i.tint = !!(o.tint || o.paint)?.test(mat.name); if (i.tint) i.instanceColor = new T.InstancedBufferAttribute(new Float32Array(o.n * 3).fill(1), 3); scene.add(i); list.push(i); });
    kinds[k] = { o, list, depth: z.z * s }; wait = 0; }).catch(e => console.warn('model missing', k, e.message));
  return {
    slots, clear() { slots.length = 0; wait = 0; }, get ready() { return Object.keys(kinds).length === Object.keys(M).length; },
    add(k, x, y, z, ry, hide, tint = 0xffffff, front) { slots.push({ k, x, y, z, ry, tint, front, hide: hide.filter(h => h[2] > h[1]), on: false, keep: null }); },
    update(me, dt) {
      if ((wait -= dt) > 0) return; wait = .35;
      for (const k in kinds) { const { o, list, depth } = kinds[k], near = []; for (const s of slots) if (s.k === k) { s.r = Math.hypot(s.x - me.x, s.z - me.z); if (s.r < o.far + (s.on ? 12 : 0)) near.push(s); else if (s.on) show(s, false); } near.sort((a, b) => a.r - b.r); for (const s of near.splice(o.n)) if (s.on) show(s, false);
        near.forEach((s, i) => { if (!s.on) show(s, true); const back = s.front === undefined ? 0 : s.front - depth / 2; m.compose(P.set(s.x + Math.sin(s.ry) * back, s.y, s.z + Math.cos(s.ry) * back), q.setFromAxisAngle(Y, s.ry), S.setScalar(s.s || 1)); for (const l of list) { l.setMatrixAt(i, m); if (l.tint) C.set(s.tint).toArray(l.instanceColor.array, i * 3); } });
        for (const l of list) { l.count = near.length; l.instanceMatrix.needsUpdate = true; if (l.tint) l.instanceColor.needsUpdate = true; } }
    } };
  // the light version steps aside while the detailed one is shown
  function show(s, on) { s.on = on; if (on) s.keep = s.hide.map(([o, a, b]) => o.instanceMatrix.array.slice(a * 16, b * 16)); s.hide.forEach(([o, a, b], i) => { if (on) for (let j = a; j < b; j++) o.setMatrixAt(j, zero); else o.instanceMatrix.array.set(s.keep[i], a * 16); o.instanceMatrix.needsUpdate = true; }); }
}
