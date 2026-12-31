// Endless farmland that follows the player: ground, roads, grass, poles, farms, trees, blowing dust.
import * as T from 'three'; import { height, roadDist, ROAD_GAP } from '../terrain.js'; import { SUN } from './storm.js'; import { makeTown } from './town.js';
const NOISE = `float h3(vec3 p){p=fract(p*.3183+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
float n3(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(mix(mix(h3(i),h3(i+vec3(1,0,0)),f.x),mix(h3(i+vec3(0,1,0)),h3(i+vec3(1,1,0)),f.x),f.y),mix(mix(h3(i+vec3(0,0,1)),h3(i+vec3(1,0,1)),f.x),mix(h3(i+vec3(0,1,1)),h3(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm(vec3 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*n3(p);p=p*2.03+7.;a*=.5;}return s;}`;
// same formula as terrain.js, so what you see is what the wheels touch
const HEIGHT = `float rdist(vec2 p){vec2 r=abs(p-floor(p/${ROAD_GAP}.+.5)*${ROAD_GAP}.);return min(r.x,r.y);}
float ground(vec2 p){return (3.2*sin(p.x*.0113+1.)*cos(p.y*.0097)+1.8*sin(p.x*.021-p.y*.017)+.35*sin(p.y*.06+p.x*.043))*smoothstep(7.,110.,rdist(p));}`;
const rnd = (a, b = 0, c = 0) => { const s = Math.sin(a * 127.1 + b * 311.7 + c * 74.7) * 43758.5453; return s - Math.floor(s); };
export function makeLand(scene, grassCount = 26000) {
  const U = { time: { value: 0 }, me: { value: new T.Vector2() }, w: { value: new T.Vector2() }, blow: { value: new T.Vector2() }, vis: { value: 0 } };
  scene.fog = new T.FogExp2(new T.Color(.30, .33, .33), .00022);
  const sun = new T.DirectionalLight(0xffdcb4, 1.7); sun.castShadow = true; const big = grassCount > 20000, sr = big ? 34 : 20; sun.shadow.mapSize.setScalar(big ? 2048 : 1024); sun.shadow.radius = 4; sun.shadow.bias = -.0004; sun.shadow.normalBias = .03;
  Object.assign(sun.shadow.camera, { left: -sr, right: sr, top: sr, bottom: -sr, near: 1, far: 190 }); const hemi = new T.HemisphereLight(0xa9bcc4, 0x4a4a34, 1.0); scene.add(sun, sun.target, hemi);
  // ground
  const N = 240, g = new T.PlaneGeometry(2, 2, N, N).rotateX(-Math.PI / 2), a = g.attributes.position, e = v => Math.sign(v) * Math.abs(v) ** 2.3 * 9000; for (let i = 0; i < a.count; i++) a.setXYZ(i, e(a.getX(i)), 0, e(a.getZ(i)));
  const land = new T.MeshStandardMaterial({ roughness: .95 });
  land.onBeforeCompile = s => { Object.assign(s.uniforms, U); s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 wp;uniform vec2 me;' + HEIGHT).replace('#include <beginnormal_vertex>', `vec2 gp=position.xz+me;vec3 objectNormal=normalize(vec3(ground(gp-vec2(.5,0.))-ground(gp+vec2(.5,0.)),1.,ground(gp-vec2(0.,.5))-ground(gp+vec2(0.,.5))));`).replace('#include <begin_vertex>', 'vec3 transformed=vec3(gp.x,ground(gp),gp.y);wp=transformed;');
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec3 wp;float wet;' + NOISE).replace('#include <color_fragment>', `
      float far=length(wp-cameraPosition);vec2 r=abs(wp.xz-floor(wp.xz/${ROAD_GAP}.+.5)*${ROAD_GAP}.);bool ns=r.x<r.y;float d=min(r.x,r.y),al=ns?wp.z:wp.x;
      float n=fbm(wp*.35),big=fbm(wp*.02),f=far<120.?n3(wp*9.):.5,fine=far<60.?n3(wp*38.):.5;vec2 id=floor(wp.xz/200.);float k=h3(vec3(id,2.));
      vec3 crop=k<.38?vec3(.105,.150,.040):k<.68?vec3(.300,.235,.090):vec3(.115,.080,.050);float row=sin((h3(vec3(id,5.))>.5?wp.x:wp.z)*5.5);
      crop*=.85+.22*row*smoothstep(160.,20.,far)+.35*(n-.5)+.5*(big-.5);
      vec3 grass=mix(vec3(.075,.110,.030),vec3(.185,.185,.070),n)*(.75+.5*f);vec3 c=mix(grass,crop,smoothstep(16.,19.,d));
      float edge=d+n*.5;c=mix(vec3(.24,.20,.15)*(.7+.5*fine),c,smoothstep(5.2,6.1,edge));wet=0.;
      if(d<4.2){float patchy=fbm(wp*vec3(.5,1.,.12));wet=smoothstep(.45,.65,patchy);c=mix(vec3(.080),vec3(.045),wet)*(.75+.5*fine);
        if(min(max(r.x,r.y),999.)>9.){if(abs(d-3.75)<.07)c=mix(c,vec3(.62),.6+.2*f);if(d<.075&&mod(al,12.)<4.)c=mix(c,vec3(.75,.50,.08),.85);}}
      diffuseColor.rgb=c;`).replace('#include <roughnessmap_fragment>', 'float roughnessFactor=mix(.95,.34,wet);'); };
  const ground = new T.Mesh(g, land); ground.frustumCulled = false; ground.receiveShadow = true; scene.add(ground);
  // grass that wraps around the player and bends with the wind
  const blade = new T.InstancedBufferGeometry(), v = []; for (let i = 0; i < 6; i++) { const q = i * 2.4, r = .05 + .05 * (i % 3), x = Math.cos(q) * r, z = Math.sin(q) * r, h = .3 + .1 * (i % 4), w = .015; v.push(x - w * Math.sin(q), 0, z + w * Math.cos(q), x + w * Math.sin(q), 0, z - w * Math.cos(q), x * 2.2, h, z * 2.2); }
  blade.setAttribute('position', new T.Float32BufferAttribute(v, 3)); blade.setAttribute('normal', new T.Float32BufferAttribute(v.map((_, i) => i % 3 === 1 ? 1 : 0), 3));
  const sd = new Float32Array(grassCount * 3); for (let i = 0; i < sd.length; i++) sd[i] = Math.random(); blade.setAttribute('sd', new T.InstancedBufferAttribute(sd, 3)); blade.instanceCount = grassCount;
  const gm = new T.MeshStandardMaterial({ side: T.DoubleSide, roughness: .85 }); gm.onBeforeCompile = s => { Object.assign(s.uniforms, U); s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nattribute vec3 sd;varying float gc;uniform float time;uniform vec2 me,w;' + HEIGHT).replace('#include <begin_vertex>', `
      vec2 o=me+mod(sd.xy*110.-me,110.)-55.;float dd=distance(o,me),sc=(.8+sd.z*1.5)*smoothstep(55.,40.,dd)*step(6.3,rdist(o))*(rdist(o)>17.?.55:1.);float sp=length(w),b=min(1.,sp/50.);
      vec3 transformed=position*sc;transformed.xz+=position.y*sc*(w/max(sp,.1))*(b*1.2+(.12+b*.35)*sin(time*(3.+b*9.)+o.x*.6+o.y*.35));transformed.y*=1.-.45*b;transformed+=vec3(o.x,ground(o)-.02,o.y);gc=sd.z;`);
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying float gc;').replace('#include <color_fragment>', 'diffuseColor.rgb=mix(vec3(.075,.115,.030),vec3(.21,.20,.075),gc);'); };
  const grass = new T.Mesh(blade, gm); grass.frustumCulled = false; scene.add(grass);
  // things that repeat per 800 m block
  const mat = (c, r = .95) => new T.MeshStandardMaterial({ color: c, roughness: r }), inst = (geo, m, n) => { const o = new T.InstancedMesh(geo, m, n); o.frustumCulled = false; o.count = 0; scene.add(o); return o; };
  // trees: leaf cards on a rounded crown, lit as one soft mass
  const leaf = document.createElement('canvas'); leaf.width = leaf.height = 128; { const c = leaf.getContext('2d'); for (let i = 0; i < 190; i++) { const a = rnd(i, 1) * 6.28, d = Math.sqrt(rnd(i, 2)) * 54, l = 120 + rnd(i, 3) * 135 | 0; c.fillStyle = `rgb(${l},${l},${l})`; c.save(); c.translate(64 + Math.cos(a) * d, 64 + Math.sin(a) * d); c.rotate(rnd(i, 4) * 6.28); c.beginPath(); c.ellipse(0, 0, 8, 3.6, 0, 0, 7); c.fill(); c.restore(); } }
  const leafT = new T.CanvasTexture(leaf); leafT.anisotropy = 4; const treeG = new T.BufferGeometry(); { const p = [], n = [], u = [], c = [], A = new T.Vector3(), B = new T.Vector3(), C = new T.Vector3(), N = new T.Vector3(); for (let i = 0; i < 58; i++) { const y = 1 - 2 * (i + .5) / 58, r = Math.sqrt(1 - y * y), a = i * 2.4, k = .55 + .4 * rnd(i, 7); C.set(Math.cos(a) * r * k, y * k * .85 + 1.25 + .12 * rnd(i, 8), Math.sin(a) * r * k); N.set(Math.cos(a) * r, y + .25, Math.sin(a) * r).normalize(); A.set(rnd(i, 9) - .5, rnd(i, 10) - .5, rnd(i, 11) - .5).cross(N).normalize().multiplyScalar(.42); B.copy(A).cross(N).normalize().multiplyScalar(.42); for (const [s, t] of [[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]]) { p.push(C.x + A.x * s + B.x * t, C.y + A.y * s + B.y * t, C.z + A.z * s + B.z * t); n.push(N.x, N.y, N.z); u.push(s * .5 + .5, t * .5 + .5); const l = .5 + .5 * (y * .5 + .5); c.push(l, l, l); } } treeG.setAttribute('position', new T.Float32BufferAttribute(p, 3)); treeG.setAttribute('normal', new T.Float32BufferAttribute(n, 3)); treeG.setAttribute('uv', new T.Float32BufferAttribute(u, 2)); treeG.setAttribute('color', new T.Float32BufferAttribute(c, 3)); }
  const leafM = new T.MeshStandardMaterial({ color: 0x4a5c2c, map: leafT, alphaTest: .5, side: T.DoubleSide, roughness: .9, vertexColors: true }); leafM.onBeforeCompile = s => { Object.assign(s.uniforms, U); s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nuniform float time;uniform vec2 w;').replace('#include <begin_vertex>', 'vec3 transformed=position;{float sp=length(w),k=min(sp,45.)*.0065*position.y*position.y*(1.+.35*sin(time*(2.+sp*.08)+instanceMatrix[3].x));transformed.xz+=(w/max(sp,.1))*k;}'); };
  const O = { pole: inst(new T.CylinderGeometry(.13, .17, 9.5, 8).translate(0, 4.7, 0), mat(0x3b3026), 1200), arm: inst(new T.BoxGeometry(2.4, .13, .13).translate(0, 8.8, 0), mat(0x3b3026), 1200), tree: inst(treeG, leafM, 1100), trunk: inst(new T.CylinderGeometry(.13, .24, 1.6, 6).translate(0, .8, 0), mat(0x2e251c), 1100), bale: inst(new T.CylinderGeometry(.85, .85, 1.5, 18).rotateZ(Math.PI / 2).translate(0, .8, 0), mat(0x8d7440), 700) }, town = makeTown(scene, inst);
  for (const k of ['tree', 'trunk', 'pole', 'bale']) O[k].castShadow = true;
  const wireG = new T.BufferGeometry(), wires = new T.LineSegments(wireG, new T.LineBasicMaterial({ color: 0x0c0e0f })); wires.frustumCulled = false; scene.add(wires);
  const m4 = new T.Matrix4(), q = new T.Quaternion(), Y = new T.Vector3(0, 1, 0), P = new T.Vector3(), S = new T.Vector3(), gone = new Set(), farms = town.solids; let cell = '', wait = 0, stale = false;
  const put = (o, x, y, z, ry, sx, sy, sz) => o.setMatrixAt(o.count++, m4.compose(P.set(x, y, z), q.setFromAxisAngle(Y, ry), S.set(sx, sy, sz)));
  function rebuild(cx, cz) {
    for (const k in O) O[k].count = 0; const wire = []; town.clear();
    for (let i = cx - 2; i <= cx + 2; i++) for (let j = cz - 2; j <= cz + 2; j++) {
      const X = i * ROAD_GAP, Z = j * ROAD_GAP;
      for (let k = 0; k < 16; k++) { const z = Z + 25 + k * 50, x = X - 13, y = height(x, z); if (roadDist(0, z) < 12 && k) continue; put(O.pole, x, y, z, 0, 1, 1, 1); put(O.arm, x, y, z, 0, 1, 1, 1); const y2 = height(x, z + 50); if (Math.abs(i - cx) < 2 && Math.abs(j - cz) < 2) for (const o of [-1.1, 0, 1.1]) for (let s = 0; s < 6; s++) for (const e of [0, 1]) { const t = (s + e) / 6; wire.push(x + o, 8.95 + y + (y2 - y) * t - 3.6 * t * (1 - t), z + t * 50); } }
      town.cell(i, j, X, Z, gone, Math.abs(i - cx) < 2 && Math.abs(j - cz) < 2);
      if (rnd(i, j, 91) > .4) for (let k = 0; k < 26; k++) { const x = X + 60 + rnd(i, j, 92) * 380 + (k % 6) * 42 + rnd(i, j, k + 500) * 14, z = Z + 60 + rnd(i, j, 93) * 420 + (k / 6 | 0) * 46 + rnd(i, j, k + 600) * 14; put(O.bale, x, height(x, z), z, rnd(k, i) * 3, 1, 1, 1); }
      for (let k = 0; k < 34; k++) { const row = k < 20, x = X + (row ? 60 + (k % 20) * 9 + rnd(i, j, 60) * 400 : 30 + rnd(i, j, k + 200) * 740), z = Z + (row ? 200 + rnd(i, j, 61) * 400 + rnd(i, j, k) * 5 : 30 + rnd(i, j, k + 300) * 740); if (roadDist(x, z) < 24) continue; if (town.near(x, z, 9)) continue; const s = 2.6 + rnd(i, j, k + 400) * 2.6, y = height(x, z) - .2; put(O.tree, x, y, z, k, s, s * (1 + .3 * rnd(k)), s); put(O.trunk, x, y, z, 0, s * .8, s * .6, s * .8); }
    }
    for (const k in O) O[k].instanceMatrix.needsUpdate = true; town.done(); wireG.setAttribute('position', new T.Float32BufferAttribute(wire, 3));
  }
  // dust streaks and flying debris, carried by the real wind at the player
  const strip = n => { const s = new Float32Array(n * 8), e = new Float32Array(n * 2); for (let i = 0; i < n; i++) { for (let j = 0; j < 4; j++) s[i * 8 + j] = s[i * 8 + 4 + j] = Math.random(); e[i * 2 + 1] = 1; } const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(new Float32Array(n * 6), 3)); g.setAttribute('s', new T.BufferAttribute(s, 4)); g.setAttribute('e', new T.BufferAttribute(e, 1)); return g; };
  const streak = new T.LineSegments(strip(900), new T.ShaderMaterial({ uniforms: U, transparent: true, depthWrite: false, vertexShader: `attribute vec4 s;attribute float e;uniform vec2 me,w,blow;uniform float time;varying float a;${HEIGHT}void main(){vec2 o=me+mod(s.xy*70.+blow*(.7+.5*s.w)-me,70.)-35.;a=smoothstep(35.,22.,distance(o,me))*(1.-e*.8);vec3 p=vec3(o.x,ground(o)+.1+s.z*s.z*8.+.2*sin(time*5.+s.w*60.),o.y);p.xz+=w*e*.022;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);}`, fragmentShader: 'varying float a;uniform float vis;void main(){gl_FragColor=vec4(.34,.29,.22,a*vis);}' })); streak.frustumCulled = false; scene.add(streak);
  const jg = new T.InstancedBufferGeometry().copy(new T.BoxGeometry(.5, .03, .14)), js = new Float32Array(240 * 4); for (let i = 0; i < js.length; i++) js[i] = Math.random(); jg.setAttribute('s', new T.InstancedBufferAttribute(js, 4)); jg.instanceCount = 240;
  const junk = new T.Mesh(jg, new T.ShaderMaterial({ uniforms: U, vertexShader: `attribute vec4 s;uniform vec2 me,blow;uniform float time,vis;varying float l;${HEIGHT}mat2 R(float a){float c=cos(a),d=sin(a);return mat2(c,-d,d,c);}void main(){vec2 o=me+mod(s.xy*90.+blow*(.5+.4*s.w)-me,90.)-45.;vec3 p=position*(.25+s.z*s.z*1.6)*step(s.w,vis*2.-.5);p.xy=R(time*9.*s.z+s.x*9.)*p.xy;p.yz=R(time*7.*s.w+s.y*9.)*p.yz;l=.5+.5*p.y;gl_Position=projectionMatrix*viewMatrix*vec4(p+vec3(o.x,ground(o)+.4+s.z*7.+sin(time*3.+s.x*40.),o.y),1.);}`, fragmentShader: 'varying float l;void main(){gl_FragColor=vec4(vec3(.09,.07,.05)*(.6+l),1.);}' })); junk.frustumCulled = false; scene.add(junk);
  // dust puffs from tires and deployment
  const puffG = new T.InstancedBufferGeometry().copy(new T.PlaneGeometry(1, 1)), PN = 140, pp = new Float32Array(PN * 4), pq = new Float32Array(PN * 2); puffG.setAttribute('p', new T.InstancedBufferAttribute(pp, 4)); puffG.setAttribute('q', new T.InstancedBufferAttribute(pq, 2)); puffG.instanceCount = PN;
  const puffs = [...Array(PN)].map(() => ({ x: 0, y: 0, z: 0, vx: 0, vy: 0, vz: 0, t: 9, max: 1, s: 1 })); let pi = 0;
  const pm = new T.Mesh(puffG, new T.ShaderMaterial({ transparent: true, depthWrite: false, vertexShader: 'attribute vec4 p;attribute vec2 q;varying vec2 u;varying float a;void main(){u=uv*2.-1.;a=q.x;vec4 v=viewMatrix*vec4(p.xyz,1.);v.xy+=position.xy*p.w;gl_Position=projectionMatrix*v;}', fragmentShader: 'varying vec2 u;varying float a;void main(){float r=1.-length(u);if(r<0.)discard;gl_FragColor=vec4(.26,.22,.165,a*smoothstep(0.,.9,r));}' })); pm.frustumCulled = false; scene.add(pm);
  const puff = (x, y, z, vx, vy, vz, s, max = 1.3) => { Object.assign(puffs[pi++ % PN], { x, y, z, vx, vy, vz, s, max, t: 0 }); };
  function update(time, dt, me, wind, tor) {
    U.time.value = time; U.me.value.set(me.x, me.z); U.w.value.set(wind.x, wind.z); U.blow.value.x += wind.x * dt; U.blow.value.y += wind.z * dt; const sp = Math.hypot(wind.x, wind.z); U.vis.value = Math.min(1, Math.max(0, sp - 14) / 55);
    sun.position.copy(me).addScaledVector(SUN, 95); sun.target.position.copy(me);
    const cx = Math.floor(me.x / ROAD_GAP), cz = Math.floor(me.z / ROAD_GAP), key = cx + ',' + cz; let dirty = key !== cell;
    wait -= dt; const hit = []; if (tor) for (const f of farms) if (!gone.has(f.id) && Math.hypot(f.x - tor.x, f.z - tor.z) < tor.r + f.hx * .5) { gone.add(f.id); dirty = true; hit.push(f); }
    if (dirty) stale = true; if (stale && (wait <= 0 || key !== cell)) { stale = false; wait = .25; cell = key; rebuild(cx, cz); }
    puffs.forEach((p, i) => { p.t += dt; const a = p.t / p.max; if (a < 1) { p.vx += (wind.x * .25 - p.vx) * dt * 1.2; p.vz += (wind.z * .25 - p.vz) * dt * 1.2; p.x += p.vx * dt; p.y += p.vy * dt; p.z += p.vz * dt; } pp.set([p.x, p.y, p.z, a < 1 ? p.s * (1 + a * 3) : 0], i * 4); pq[i * 2] = a < 1 ? .5 * (1 - a) * Math.min(1, a * 8) : 0; }); puffG.attributes.p.needsUpdate = puffG.attributes.q.needsUpdate = true; return hit;
  }
  return { update, puff, farms, gone, sun, hemi, grass, reset() { gone.clear(); cell = ''; } };
}
