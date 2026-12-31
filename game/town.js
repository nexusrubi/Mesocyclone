// Farms, houses, shops and landmarks. Walls, windows, doors and siding are drawn in the shader, so hundreds of buildings stay cheap.
import * as T from 'three'; import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js'; import { height, ROAD_GAP } from '../terrain.js';
const rnd = (a, b = 0, c = 0) => { const s = Math.sin(a * 127.1 + b * 311.7 + c * 74.7) * 43758.5453; return s - Math.floor(s); };
const HOUSE = 0, SHOP = 1, METAL = 2, PLAIN = 3, SHINGLE = 4, GABLE = 5;
const WALL = `float hh(vec2 p){return fract(sin(dot(p,vec2(12.98,78.23)))*43758.5);}`;
function wallMaterial() {
  const m = new T.MeshStandardMaterial({ roughness: .85 });
  m.onBeforeCompile = s => {
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nattribute vec2 sty;varying vec3 bp,bn,bs;varying vec2 bt;').replace('#include <begin_vertex>', '#include <begin_vertex>\nbs=vec3(length(instanceMatrix[0].xyz),length(instanceMatrix[1].xyz),length(instanceMatrix[2].xyz));bp=position*bs;bn=normal;bt=sty;');
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec3 bp,bn,bs;varying vec2 bt;float gl,lit;' + WALL).replace('#include <color_fragment>', `#include <color_fragment>
     gl=0.;lit=0.;float sd=floor(bt.y*97.+.5);vec3 fc=floor(bn+.5);vec3 k=diffuseColor.rgb;bool sx=abs(bn.x)>.5;float u=sx?bp.z:bp.x,W=sx?bs.z:bs.x,v=bp.y,near=smoothstep(140.,30.,length(vViewPosition));bool front=bn.z>.5;
     if(bt.x<3.5&&abs(bn.y)<.5){
      if(bt.x<.5){k*=1.-.22*near*smoothstep(.22,.0,fract(v/.19));
       float n=max(1.,floor(W/2.9)),cw=W/n,cx=(u+W*.5)/cw,ci=floor(cx);vec2 q=vec2((fract(cx)-.5)*cw,mod(v,2.8)-1.55);float fl=floor(v/2.8);bool door=front&&fl<.5&&ci==floor(n*.5);
       if(door){float w=max(abs(q.x)-.5,v-2.15);if(w<.12)k=vec3(.55);if(w<0.){k=mix(vec3(.20,.05,.04),vec3(.05,.09,.12),step(.5,hh(vec2(sd,3.))));if(max(abs(q.x)-.3,abs(v-1.6)-.3)<0.)gl=1.;}}
       else if(v<bs.y-.35&&fl*2.8+2.3<bs.y){float w=max(abs(q.x)-.52,abs(q.y)-.68);if(w<.10)k=vec3(.58);if(w<0.){gl=1.;if(min(abs(q.x),abs(q.y))<.025){gl=0.;k=vec3(.5);}}}
       if(v<.35)k=vec3(.22);
       if(gl>.5)lit=step(.70,hh(vec2(ci+sd*3.,fl+5.*fc.x+9.*fc.z)));
      }else if(bt.x<1.5){vec2 b=vec2(u/.23,v/.075);b.x+=.5*mod(floor(b.y),2.);k*=.86+.22*hh(floor(b));k*=1.-.35*near*step(min(fract(b.x)*3.,fract(b.y)),.13);
       if(front){float n=max(1.,floor(W/3.4)),cw=W/n,cx=(u+W*.5)/cw,ci=floor(cx),q=(fract(cx)-.5)*cw;if(v<2.9&&abs(q)<cw*.44){k=vec3(.07);if(v>.5&&v<2.6&&abs(q)<cw*.40){gl=1.;lit=step(.35,hh(vec2(ci,sd)));}}
        if(v>3.05&&v<3.75)k=mix(vec3(.30,.07,.05),mix(vec3(.05,.13,.20),vec3(.06,.16,.09),step(.66,bt.y)),step(.33,bt.y));
        float r=max(abs(q)-.45,abs(v-5.3)-.75);if(bs.y>6.5&&r<.12){k=vec3(.42,.38,.32);if(r<0.)gl=1.;}}
       if(v>bs.y-.4)k=vec3(.33,.31,.28);
      }else if(bt.x<2.5){k*=.80+.28*smoothstep(.0,.35,abs(fract(u/.32)-.5));if(front&&abs(u)<W*.22&&v<bs.y*.72){k*=.55;if(abs(abs(u)-W*.22)<.14||v>bs.y*.72-.16||abs(u)<.07)k=vec3(.55);}
      }else k*=.80+.25*hh(floor(vec2(u*.7,v*.12)))+.1*sin(u*4.);
      k*=mix(.62,1.,smoothstep(0.,1.2,v));k*=1.-.25*smoothstep(bs.y-.7,bs.y,v)*step(bt.x,.5);
     }else if(bt.x>4.5&&abs(bn.z)>.5)k=vec3(.50,.49,.45)*(1.-.22*near*smoothstep(.22,0.,fract(bp.y/.19)));
     else if(bt.x>3.5){vec2 b=vec2(bp.z/.32,bp.y/.13);b.x+=.5*mod(floor(b.y),2.);k*=mix(1.,.74+.42*hh(floor(b)),near);}
     if(gl>.5)k=vec3(.018,.024,.028);diffuseColor.rgb=k;`).replace('#include <roughnessmap_fragment>', 'float roughnessFactor=gl>.5?.08:.86;').replace('#include <emissivemap_fragment>', '#include <emissivemap_fragment>\ntotalEmissiveRadiance+=lit*vec3(1.,.60,.25)*.38;');
  }; return m;
}
const colored = (g, c) => { const n = g.attributes.position.count, a = new Float32Array(n * 3), k = new T.Color(c); for (let i = 0; i < n; i++) k.toArray(a, i * 3); g.setAttribute('color', new T.BufferAttribute(a, 3)); return g.index ? g.toNonIndexed() : g; };
const box = (x, y, z, w, h, d, c) => colored(new T.BoxGeometry(w, h, d).translate(x, y, z), c), cyl = (x, y, z, a, b, h, c, s = 14) => colored(new T.CylinderGeometry(a, b, h, s).translate(x, y, z), c);
function carGeo() {                                          // unpainted parts are dark, white parts take the car's color
  const cab = new T.BoxGeometry(1.62, .58, 2.3).translate(0, 1.18, -.2), p = cab.attributes.position; for (let i = 0; i < p.count; i++) if (p.getY(i) > 1.2) { p.setX(i, p.getX(i) * .82); p.setZ(i, (p.getZ(i) + .2) * .68 - .3); } cab.computeVertexNormals();
  const w = [[.8, 1.35], [-.8, 1.35], [.8, -1.35], [-.8, -1.35]].map(([x, z]) => colored(new T.CylinderGeometry(.33, .33, .22, 14).rotateZ(Math.PI / 2).translate(x, .33, z), 0x0b0b0c));
  return mergeGeometries([box(0, .66, 0, 1.78, .52, 4.4, 0xffffff), box(0, 1.475, -.3, 1.3, .05, 1.5, 0xffffff), colored(cab, 0x0a0e11), box(0, .5, 2.2, 1.7, .22, .12, 0x15171a), box(0, .5, -2.2, 1.7, .22, .12, 0x15171a), box(.62, .75, 2.2, .36, .14, .06, 0xfff4d8), box(-.62, .75, 2.2, .36, .14, .06, 0xfff4d8), box(.7, .78, -2.2, .3, .16, .06, 0x8a0c08), box(-.7, .78, -2.2, .3, .16, .06, 0x8a0c08), ...w]);
}
function towerGeo() { const legs = [0, 1, 2, 3, 4, 5].map(i => { const a = i * Math.PI / 3; return colored(new T.CylinderGeometry(.22, .28, 27, 8).translate(Math.cos(a) * 5.2, 13.5, Math.sin(a) * 5.2), 0x9aa4a6); }), rings = [9, 18].map(y => colored(new T.TorusGeometry(5.2, .1, 6, 24).rotateX(Math.PI / 2).translate(0, y, 0), 0x9aa4a6)); return mergeGeometries([...legs, ...rings, cyl(0, 13, 0, .9, .9, 26, 0x9aa4a6), colored(new T.SphereGeometry(6.6, 28, 16).scale(1, .72, 1).translate(0, 30, 0), 0xc7d0d0), colored(new T.TorusGeometry(6.7, .16, 6, 32).rotateX(Math.PI / 2).translate(0, 29.4, 0), 0x7d8789), cyl(0, 35, 0, .3, .6, 1.4, 0x9aa4a6)]); }
function elevatorGeo() { const a = []; for (let i = 0; i < 4; i++) for (const x of [0, 7]) a.push(cyl(x, 14, i * 7, 3.6, 3.6, 28, 0xb3afa3, 24)); a.push(box(3.5, 31, 10.5, 5, 6, 26, 0xaaa699), box(3.5, 20, -6, 7, 40, 6, 0xb3afa3), box(3.5, 41, -6, 8, 3, 7, 0x8f8b80), box(-8, 3.5, 6, 9, 7, 14, 0x8a8f90)); return mergeGeometries(a); }
function steepleGeo() { return mergeGeometries([box(0, 6.5, 0, 3.2, 13, 3.2, 0xc9c6bb), colored(new T.ConeGeometry(2.5, 8, 4).rotateY(Math.PI / 4).translate(0, 17, 0), 0x3b4144), box(0, 21.6, 0, .12, 1.5, .12, 0xd8d8d0), box(0, 21.8, 0, .8, .12, .12, 0xd8d8d0)]); }
function canopyGeo() { return mergeGeometries([box(0, 4.6, 0, 13, .7, 8, 0xd8d6cf), box(0, 4.6, 4.03, 13, .5, .06, 0xb3221a), box(0, 4.6, -4.03, 13, .5, .06, 0xb3221a), ...[-4, 4].flatMap(x => [box(x, 2.2, 0, .35, 4.4, .35, 0xb8b8b4), box(x + .1, .85, 1.3, .7, 1.7, .5, 0xb3221a), box(x + .1, .85, -1.3, .7, 1.7, .5, 0xb3221a)]), box(9, 3.4, 4, .2, 6.8, .2, 0x55595a), box(9, 7, 4, .4, 2.6, 3, 0xb3221a)]); }
export function makeTown(scene, inst) {
  const boxG = new T.BoxGeometry(1, 1, 1).translate(0, .5, 0), roofG = new T.ExtrudeGeometry(new T.Shape([new T.Vector2(-.54, 0), new T.Vector2(.54, 0), new T.Vector2(0, 1)]), { depth: 1.05, bevelEnabled: false }).translate(0, 0, -.525), WM = wallMaterial(), vc = new T.MeshStandardMaterial({ vertexColors: true, roughness: .55 }), NW = 9000, NR = 3600;
  const mk = (g, n) => { g = g.clone(); g.setAttribute('sty', new T.InstancedBufferAttribute(new Float32Array(n * 2), 2)); const o = inst(g, WM, n); o.instanceColor = new T.InstancedBufferAttribute(new Float32Array(n * 3), 3); o.castShadow = o.receiveShadow = true; return o; }, wall = mk(boxG, NW), roof = mk(roofG, NR);
  const V = { car: inst(carGeo(), vc, 1500), tower: inst(towerGeo(), vc, 30), elev: inst(elevatorGeo(), vc, 30), steeple: inst(steepleGeo(), vc, 30), canopy: inst(canopyGeo(), vc, 30), silo: inst(mergeGeometries([cyl(0, 7, 0, 3, 3, 14, 0x98a0a2, 22), colored(new T.SphereGeometry(3, 22, 8, 0, 7, 0, Math.PI / 2).scale(1, .7, 1).translate(0, 14, 0), 0xb7bfc1)]), vc, 160) }; V.car.instanceColor = new T.InstancedBufferAttribute(new Float32Array(1500 * 3), 3); for (const k in V) V[k].castShadow = true;
  const m = new T.Matrix4(), q = new T.Quaternion(), Y = new T.Vector3(0, 1, 0), P = new T.Vector3(), S = new T.Vector3(), C = new T.Color(), solids = []; let detail = true; const all = [wall, roof, ...Object.values(V)];
  const put = (o, x, y, z, ry, sx, sy, sz, col, sty, seed) => { if (o.count >= o.instanceMatrix.count) return; const i = o.count++; o.setMatrixAt(i, m.compose(P.set(x, y, z), q.setFromAxisAngle(Y, ry), S.set(sx, sy, sz))); if (col !== undefined && o.instanceColor) C.set(col).toArray(o.instanceColor.array, i * 3); if (sty !== undefined) { o.geometry.attributes.sty.array[i * 2] = sty; o.geometry.attributes.sty.array[i * 2 + 1] = seed; } };
  // everything is placed around a lot: x to the side, z toward the street
  const lot = (x, z, turn) => { const c = Math.cos(turn), s = Math.sin(turn), y = height(x, z) - .25; return { x, y, z, at: (o, a, b, sx, sy, sz, col, sty, seed, up = 0, ry = 0) => put(o, x + a * c + b * s, y + up, z - a * s + b * c, turn + ry, sx, sy, sz, col, sty, seed) }; };
  const solid = (id, x, z, hx, hz, turn) => { const swap = Math.abs(Math.sin(turn)) > .5; solids.push({ id, x, z, hx: swap ? hz : hx, hz: swap ? hx : hz }); };
  const PAINT = [0xc9c4b6, 0xd6d3c9, 0x8fa0a6, 0xa9a184, 0x7f8f7a, 0xb59a7c, 0x6f8391, 0xd9d2ba, 0x9a5a48], ROOF = [0x3c3f42, 0x4b4038, 0x54504a, 0x35302d, 0x5a3a32], BRICK = [0x7b3f30, 0x8c5a41, 0x6b4a3b, 0x9a8a74, 0x5d3a33], PAINTC = [0x9ea3a6, 0x17191b, 0x7b1712, 0x1e3a5f, 0xd9dad6, 0x3d4a3a, 0x6b5a45];
  const rubble = (L, w, d, s, col) => { for (let i = 0; i < 9; i++) L.at(wall, (rnd(s, i) - .5) * w * 1.3, (rnd(s, i, 2) - .5) * d * 1.3, 1 + rnd(s, i, 3) * 3.5, .12 + rnd(s, i, 4) * .5, .4 + rnd(s, i, 5) * 2, i % 3 ? 0x6b5c49 : col, PLAIN, 0, .1, rnd(s, i, 6) * 6); };
  function house(id, x, z, turn, s, gone) {
    const L = lot(x, z, turn), two = rnd(s, 1) > .55, w = 9 + rnd(s, 2) * 4, d = 7.5 + rnd(s, 3) * 2, h = two ? 5.7 : 2.95, c = PAINT[rnd(s, 4) * PAINT.length | 0], rc = ROOF[rnd(s, 5) * ROOF.length | 0], side = rnd(s, 6) > .5 ? 1 : -1, cross = rnd(s, 7) > .5; if (gone.has(id)) return rubble(L, w + 5, d, s, c);
    solid(id, x, z, w * .5 + 2.5, d * .5 + .8, turn); L.at(wall, 0, 0, w, h, d, c, HOUSE, rnd(s, 8)); L.at(roof, 0, 0, cross ? w : d, d * .34, cross ? d : w, rc, GABLE, 0, h, cross ? 0 : Math.PI / 2);
    const gw = 5.6; L.at(wall, side * (w / 2 + gw / 2 - .1), -.6, gw, 2.7, 6.4, c, METAL, 0); L.at(roof, side * (w / 2 + gw / 2 - .1), -.6, gw, 1.7, 6.4, rc, GABLE, 0, 2.7);   // garage
    if (detail) { L.at(wall, -side * w * .12, d / 2 + .9, w * .55, .16, 1.9, 0xb8b5aa, PLAIN, 0, 2.5); for (const a of [-1, 1]) L.at(wall, -side * w * .12 + a * w * .25, d / 2 + 1.7, .14, 2.5, .14, 0xd0cdc4, PLAIN, 0); L.at(wall, -side * w * .12, d / 2 + .9, w * .55, .32, 1.9, 0x77736a, PLAIN, 0);   // porch
    L.at(wall, -side * w * .3, -d * .12, .8, h + d * .34 + .8, .8, 0x6f4a3c, PLAIN, 0); L.at(wall, side * (w / 2 + gw / 2), d / 2 + 3.2, 3.4, .27, 7.5, 0x77756f, PLAIN, 0);   // chimney, driveway
    }
    if (rnd(s, 9) > .35) L.at(V.car, side * (w / 2 + gw / 2), d / 2 + 3.4, 1, 1, 1, PAINTC[rnd(s, 10) * 7 | 0], undefined, 0, .27, rnd(s, 11) > .5 ? 0 : Math.PI);
  }
  function shop(id, x, z, turn, s, gone, w = 11) {
    const L = lot(x, z, turn), h = 4.7 + (rnd(s, 1) > .5 ? 3 : 0) + rnd(s, 2) * .6, d = 14, c = BRICK[rnd(s, 3) * 5 | 0]; if (gone.has(id)) return rubble(L, w, d, s, c);
    solid(id, x, z, w / 2, d / 2, turn); L.at(wall, 0, 0, w, h, d, c, SHOP, rnd(s, 4)); L.at(wall, 0, d / 2 - .1, w + .2, .5, .5, 0x8d8576, PLAIN, 0, h - .1); L.at(wall, 0, d / 2 + .8, w * .9, .1, 1.7, 0x3b2a26, PLAIN, 0, 3); L.at(wall, 1.6, -2, 2, 1.1, 2, 0x8f9496, PLAIN, 0, h); L.at(wall, 0, d / 2 + 1.9, w, .3, 3.8, 0x86847d, PLAIN, 0);
    if (rnd(s, 5) > .4) L.at(V.car, (rnd(s, 6) - .5) * 4, d / 2 + 6, 1, 1, 1, PAINTC[rnd(s, 7) * 7 | 0], undefined, 0, .25, Math.PI / 2);
  }
  function farm(id, x, z, turn, s, gone) {
    house(id + 'h', x + 34, z + 6, turn, s, gone); const L = lot(x, z, turn), c = rnd(s, 20) > .4 ? 0x64221b : 0x8f9694; if (gone.has(id)) return rubble(L, 14, 22, s, c);
    solid(id, x, z, 7, 11, turn); L.at(wall, 0, 0, 13, 5.6, 21, c, METAL, 0); L.at(roof, 0, 0, 13, 4.2, 21, 0x5b6062, SHINGLE, 0, 5.6); L.at(V.silo, -12, 5, 1, 1, 1); L.at(V.silo, -12, -2.5, 1, .8, 1); L.at(wall, -2, -26, 18, 4.2, 12, 0x93999a, METAL, 0); L.at(roof, -2, -26, 18, 2, 12, 0x6d7375, SHINGLE, 0, 4.2); L.at(V.car, 11, 8, 1.1, 1.15, 1.1, 0x3d4a3a, undefined, 0, .25, .7);
  }
  function gas(id, x, z, turn, s, gone) { const L = lot(x, z, turn); if (gone.has(id)) return rubble(L, 16, 14, s, 0xb3221a); solid(id, x, z, 7, 4.5, turn); L.at(wall, 0, 0, 14, 3.9, 9, 0xb9b3a4, SHOP, .2); L.at(V.canopy, 0, 12, 1, 1, 1); L.at(wall, 0, 11, 26, .27, 18, 0x4b4c4c, PLAIN, 0); L.at(V.car, -2, 15.2, 1, 1, 1, 0x7b1712, undefined, 0, .27, Math.PI / 2); }
  function church(id, x, z, turn, s, gone) { const L = lot(x, z, turn); if (gone.has(id)) return rubble(L, 11, 20, s, 0xd9d6cb); solid(id, x, z, 5.5, 10.5, turn); L.at(wall, 0, 0, 10, 5.4, 19, 0xd6d3c8, HOUSE, .3); L.at(roof, 0, 0, 10, 5.4, 19, 0x3b4144, GABLE, 0, 5.4); L.at(V.steeple, 0, 10.4, 1, 1, 1); }
  const kindOf = (i, j) => i === 0 && j === 0 ? 1 : i === 0 && j === -1 ? 2 : rnd(i, j, 77) < .28 ? 2 : rnd(i, j, 78) < .5 ? 1 : 0;   // 0 open country, 1 a few houses, 2 a town
  return {
    solids, near: (x, z, r) => solids.some(s => Math.abs(s.x - x) < s.hx + r && Math.abs(s.z - z) < s.hz + r),
    clear() { solids.length = 0; for (const o of all) o.count = 0; }, done() { for (const o of all) { o.instanceMatrix.needsUpdate = true; if (o.instanceColor) o.instanceColor.needsUpdate = true; if (o.geometry.attributes.sty) o.geometry.attributes.sty.needsUpdate = true; } },
    cell(i, j, X, Z, gone, close) { detail = close;                                 // the crossroads at X Z, and the farms in the block beside it
      const kind = kindOf(i, j), id = (...a) => [i, j, ...a].join(','), arms = [[1, 0], [-1, 0], [0, 1], [0, -1]];
      if (kind) arms.forEach(([ax, az], a) => { for (const sd of [1, -1]) {
        // street runs along (ax,az); lots sit to its side and face it
        const nx = az * sd, nz = ax * sd, turn = Math.atan2(-nx, -nz), place = (k, back) => [X + ax * k + nx * back, Z + az * k + nz * back], n = kind === 2 ? 9 : 4; let k0 = 24;
        if (kind === 2) for (let q = 0; q < 3; q++) { if (ax && q === 0) continue; const [x, z] = place(26 + q * 11.6, 19); shop(id(a, sd, 's', q), x, z, turn, rnd(i + a, j + sd, q) * 999, gone); k0 = 26 + 3 * 11.6 + 6; } else if (ax) k0 = 46;
        for (let q = 0; q < n; q++) { const s = rnd(i * 9 + a, j * 7 + sd, q) * 999, k = k0 + 8 + q * 25; if (rnd(s, 40) < (kind === 2 ? .12 : .4)) continue; const [x, z] = place(k, 22 + rnd(s, 41) * 5); house(id(a, sd, q), x, z, turn, s, gone); if (kind === 2 && q < 6 && ax && rnd(s, 42) > .3) { const [x2, z2] = place(k, 62 + rnd(s, 43) * 8); house(id(a, sd, q, 'b'), x2, z2, turn + Math.PI, s + 5, gone); } }
      } });
      if (kind === 1) gas(id('gas'), X - 34, Z + 30, Math.PI, 5, gone);
      if (kind === 2) { const L = lot(X + 70, Z + 100, 0); L.at(V.tower, 0, 0, 1, 1, 1); solid(id('w'), X + 70, Z + 100, 5.5, 5.5, 0); const E = lot(X - 95, Z - 110, 0); E.at(V.elev, 0, 0, 1, 1, 1); solid(id('e'), X - 91, Z - 100, 10, 18, 0); church(id('ch'), X - 62, Z + 95, Math.PI / 2, 3, gone); }
      for (let k = 0; k < 2; k++) if (rnd(i, j, k + 1) > .3) { const x = X + 300 + rnd(i, j, k + 9) * 260, z = Z + (k ? 72 : ROAD_GAP - 82) + rnd(i, j, k + 20) * 14; farm(id('f', k), x, z, k ? Math.PI : 0, rnd(i, j, k + 50) * 999, gone); }
    },
  };
}
