import * as T from 'three';
import { Vehicle, MPH } from '../sim.js'; import { VEHICLES } from '../vehicles.js'; import { height, ROAD_GAP } from '../terrain.js';
import { Storm, TYPES, STORMS } from './storm.js'; import { Life, PHASES } from './life.js'; import * as radar from './radar.js'; import { makeLand } from './land.js'; import { startSound, loop, once, quiet } from './sound.js';
if (window.createImageBitmap) window.createImageBitmap = undefined;              // makes the model loader use plain images
const { loadCar } = await import('./cars.js');
const $ = s => document.querySelector(s), clamp = (x, a, b) => Math.min(b, Math.max(a, x)), V = (...a) => new T.Vector3(...a), ss = T.MathUtils.smoothstep, MILE = 1609;
const HOLD = { d1: [136, 183], d2: [151, 217], d3: [148, 235], tiv2: [162, 222], meso: [127, 128] };  // side-on wind limits from the physics test: parked, deployed
const touch = matchMedia('(pointer:coarse)').matches; document.body.classList.toggle('touch', touch);
const store = { get: k => { try { return localStorage.getItem('meso-' + k); } catch { return null; } }, set: (k, v) => { try { localStorage.setItem('meso-' + k, v); } catch { } } };

let R; try { R = new T.WebGLRenderer({ canvas: $('#view'), powerPreference: 'high-performance' }); } catch (e) { $('#loading').textContent = 'This browser can’t show 3D graphics'; throw e; }
R.shadowMap.enabled = true; R.shadowMap.type = T.PCFSoftShadowMap;
const scene = new T.Scene(), cam = new T.PerspectiveCamera(55, 1, .25, 30000), storm = new Storm(R, touch ? .7 : 1), land = makeLand(scene, touch ? 13000 : 26000);
{ const e = new T.Scene(); e.add(new T.Mesh(new T.SphereGeometry(10, 32, 16), new T.ShaderMaterial({ side: T.BackSide, vertexShader: 'varying vec3 d;void main(){d=normalize(position);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}', fragmentShader: 'varying vec3 d;void main(){vec3 v=normalize(d);float s=max(0.,dot(v,normalize(vec3(-.6,.3,.7))));gl_FragColor=vec4(mix(mix(vec3(.62,.60,.52),vec3(.10,.13,.15),smoothstep(0.,.35,v.y)),vec3(.09,.10,.06),smoothstep(0.,-.08,v.y))+vec3(1.4,1.,.6)*pow(s,6.),1.);}' }))); scene.environment = new T.PMREMGenerator(R).fromScene(e, .02).texture; scene.environmentIntensity = .7; }

// picture quality. Each level: 3D resolution, sky width and height, sky steps, tiles across and down, tornado resolution
const dpr = devicePixelRatio || 1, LEVELS = [[.7, 1024, 384, 56, 4, 4, .7], [1, 1536, 576, 76, 6, 5, .7], [Math.min(dpr, 1.35), 2304, 832, 96, 8, 5, .7], [Math.min(dpr, 1.75), 3072, 1024, 110, 8, 6, .65], [Math.max(1.5, Math.min(dpr, 2.5)), 3584, 1280, 125, 8, 8, .6]], GFX = ['auto', 'low', 'medium', 'high', 'ultra'];
let gfx = GFX.includes(store.get('gfx')) ? store.get('gfx') : 'auto', level = gfx === 'auto' ? 2 : GFX.indexOf(gfx), slow = 0, fast = 0, capped = 9, warm = 0;
function resize() { const [p, sw, sh, st, tx, ty, ps] = LEVELS[level], w = innerWidth, h = innerHeight, k = Math.min(p, Math.sqrt(5.5e6 / (w * h))), W = Math.max(2, Math.round(w * k)), H = Math.max(2, Math.round(h * k)); R.setPixelRatio(1); R.setSize(W, H, false); storm.quality(sw, sh, st, tx, ty, ps); storm.size(W, H); cam.aspect = w / h; frameView(); }
function frameView() { const w = innerWidth, h = innerHeight; if (mode === 'garage') { const s = $('.side').getBoundingClientRect(), wide = s.width < w * .7; cam.setViewOffset(w, h, wide ? -s.width / 2 : 0, wide ? h * .02 : s.height / 2, w, h); } else cam.setViewOffset(w, h, 0, h * (touch && w < h ? .10 : .085), w, h); cam.updateProjectionMatrix(); }
// auto: steps down when frames run long, and tries again later
function tune(dt) { if (document.hidden || gfx !== 'auto' || (warm += dt) < 4 || dt > .2) return; if (dt > .030) slow += dt; else slow = Math.max(0, slow - dt); if (dt < .0185) fast += dt; else fast = Math.max(0, fast - dt * 2); if (slow > 1.5 && level > 0) { capped = level; level--; slow = fast = 0; resize(); setTimeout(() => { capped = 9; }, 60000); } else if (fast > 5 && level < Math.min(4, capped - 1)) { level++; slow = fast = 0; resize(); } }
function setGfx() { gfx = GFX[(GFX.indexOf(gfx) + 1) % 5]; store.set('gfx', gfx); capped = 9; slow = fast = warm = 0; level = gfx === 'auto' ? 2 : GFX.indexOf(gfx); gfxLabel(); resize(); }
const gfxLabel = () => { for (const b of document.querySelectorAll('.gfx')) b.textContent = 'Graphics: ' + gfx; }; for (const b of document.querySelectorAll('.gfx')) b.onclick = setGfx; gfxLabel();

// state
let mode = 'garage', carId = store.get('car') in VEHICLES ? store.get('car') : 'tiv2', type = store.get('type') in TYPES ? store.get('type') : 'random', kind = store.get('storm') in STORMS ? store.get('storm') : 'random', scope = 'ref', car, view, tor, time = 0, paused = false, camMode = 0, run, loadNo = 0;
const wind = V(), orbit = { yaw: 0, pitch: 0, t: 9 }, look = V(), eye = V(), keys = {};
const spawnCar = yaw => { car = new Vehicle(VEHICLES[carId], 2, 0, yaw); };
const TALK = ['Towers going up. Drive toward the storm', 'It’s a thunderstorm now. Watch for rotation', 'Rotation on radar. Check velocity', 'Wall cloud lowering. Get ahead of it', 'Funnel cloud', 'Tornado on the ground', 'It’s roping out'];
function setStorm(L) { tor = L; storm.setStorm(STORMS[L.storm]); storm.u.seed.value = Math.random(); sync(); storm.repaint(); }
function sync() { const S = tor.shape, U = storm.u; U.shape.value.set(S.rg, S.rt, S.pw, S.bend); U.look.value.set(S.turb, S.deb[0], S.deb[1], 0); U.form.value.set(...tor.form); U.touch.value = tor.touch; U.power.value = tor.power; U.spin.value = tor.spin; U.C.value.set(tor.x, 0, tor.z); U.gnd.value.set(tor.x, tor.z); }
function spawnStorm() {
  const L = new Life(type, kind), me = car.pos, side = Math.random() < .5 ? -1 : 1; L.x = me.x + side * (300 + Math.random() * 900); L.z = me.z - 2300 - Math.random() * 500;
  // aims for a spot well ahead of you, so you have to drive to meet it
  const ax = me.x + (Math.random() - .5) * 700, az = me.z - 700 - Math.random() * 500; L.dir = Math.atan2(ax - L.x, az - L.z); L.v = 11 + Math.random() * 4;
  L.onphase = p => { if (mode !== 'play' || run.done) return; if (p === 3 && L.lifted) { L.lifted = false; say('The funnel pulled back up. Stay with it', 3); } else if (p === 2 && L.cycle) say('Rotation is tightening up again', 3); else say(TALK[p], 3); if (p === 5) once('thunder', .6); }; setStorm(L);
}
const torR = () => tor.core, windAt = (x, z, out) => tor.wind(x, z, time, out);
function say(t, s = 3) { const m = $('#msg'); m.textContent = t; m.style.opacity = t ? 1 : 0; say.t = s; }

// garage
const radio = (box, items, cur, pick) => { const el = $(box); el.replaceChildren(...items.map(([id, name]) => { const b = document.createElement('button'); if (name.nodeType) b.append(name); else b.textContent = name; b.setAttribute('role', 'radio'); b.setAttribute('aria-checked', id === cur); b.onclick = () => { for (const o of el.children) o.setAttribute('aria-checked', o === b); b.scrollIntoView({ block: 'nearest', inline: 'nearest' }); pick(id); }; return b; })); };
const dl = (el, rows) => el.replaceChildren(...rows.map(([k, v]) => { const d = document.createElement('div'), a = document.createElement('dt'), b = document.createElement('dd'); a.textContent = k; b.textContent = v; d.append(a, b); return d; }));
async function pickCar(id) {
  carId = id; store.set('car', id); const S = VEHICLES[id], n = ++loadNo; $('#how').textContent = S.how; $('#car').textContent = S.name;
  const lb = Math.round(S.mass * 2.20462 / 100) * 100; $('#stats').replaceChildren(...[['Top speed', Math.round(S.top * MPH) + ' mph', S.top / 56], ['Weight', lb.toLocaleString() + ' lb', lb / 15000], ['Holds, parked', HOLD[id][0] + ' mph', HOLD[id][0] / 250], ['Holds, deployed', HOLD[id][1] + ' mph', HOLD[id][1] / 250]].map(([a, b, v]) => { const d = document.createElement('div'), t = document.createElement('dt'), n = document.createElement('dd'), i = document.createElement('i'); t.textContent = a; n.textContent = b; i.style.setProperty('--v', v); d.append(t, n, i); return d; })); $('#go').disabled = true; $('#loading').hidden = false; $('#loading').textContent = 'Loading ' + S.name;
  try { const v = await loadCar(id, p => { if (n === loadNo && p) $('#loading').textContent = `Loading ${S.name} ${Math.round(p * 100)}%`; }); if (n !== loadNo) return; if (view) scene.remove(view.root); view = v; scene.add(v.root); spawnCar(0); for (let i = 0; i < 90; i++) car.step(1 / 120); $('#loading').hidden = true; $('#go').disabled = false; }
  catch (e) { console.error(e); if (n === loadNo) $('#loading').textContent = `Couldn’t load ${S.name}. Pick it again to retry.`; }
}
// tornado outline drawn from the same numbers that shape the real one
function outline(t) { const pt = (k, s) => { const r = Math.max(1.4, (t.rg + (t.rt - t.rg) * k ** t.pw) * .075), b = t.bend * k * (1 - k) * 4 * Math.sin(k * 5.2 + .9) * .10; return `${(24 + b + s * r).toFixed(1)},${(30 - k * 26).toFixed(1)}`; }, a = []; for (let i = 0; i <= 12; i++) a.push(pt(i / 12, 1)); for (let i = 12; i >= 0; i--) a.push(pt(i / 12, -1)); return `<path d="M2 4h44" /><polygon points="${a.join(' ')}"/>`; }
const chip = (name, inner) => { const f = document.createElement('span'); f.className = 'chip'; if (inner) { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); s.setAttribute('viewBox', '0 0 48 32'); s.setAttribute('aria-hidden', 'true'); s.innerHTML = inner; f.append(s); } f.append(name); return f; };
const note = () => { const t = TYPES[type], k = STORMS[kind]; $('#typenote').textContent = `${k ? k.note : 'Could be any supercell shape.'} ${t ? t.note : 'You won’t know the tornado until it drops.'}`; };
function pickType(id) { type = id; store.set('type', id); note(); if (mode === 'garage') preview(); }
function pickStorm(id) { kind = id; store.set('storm', id); note(); if (mode === 'garage') preview(); }
function preview() { const L = new Life(type === 'random' ? 'cone' : type, kind === 'random' ? 'classic' : kind, true); L.strength = 1; L.shapeUp(); L.x = -420; L.z = -1500; setStorm(L); storm.u.seed.value = .1; }
function garage() { mode = 'garage'; paused = false; document.body.className = 'garage' + (touch ? ' touch' : ''); $('#card').hidden = true; $('#garage').inert = false; preview(); land.reset(); spawnCar(0); for (let i = 0; i < 90; i++) car.step(1 / 120); quiet(); frameView(); }
function start() {
  startSound(); mode = 'play'; paused = false; document.body.className = 'play' + (touch ? ' touch' : ''); $('#garage').inert = true; $('#card').hidden = true; land.reset(); spawnCar(Math.PI); car.vel.z = 0; for (const k in keys) keys[k] = false; orbit.yaw = orbit.pitch = 0; camMode = 0; eye.set(0, 0, 0);
  run = { peak: 0, score: 0, min: 1e9, lost: 0, done: false, hit: false, t: 0, stages: {} }; spawnStorm(); radar.scan(tor, STORMS[tor.storm].rain, car.pos, scope, time); $('#peak').textContent = ''; $('#limit').style.left = HOLD[carId][1] / 2.5 + '%';
  $('#steps').replaceChildren(...car.spec.stages.map(() => { const i = document.createElement('i'); i.append(document.createElement('em')); return i; }));
  say('A storm is building to the north. Go find it', 6); frameView();
}
function card(title, text, rows, again) { $('#ctitle').textContent = title; $('#ctext').textContent = text; dl($('#cstats'), rows); $('#again').textContent = again; $('#card').hidden = false; $('#again').focus({ preventScroll: true }); }
function finish(lost) {
  run.done = true; say(''); const s = Math.round(run.score), best = Math.max(s, +store.get('best') || 0); store.set('best', best); const rows = [['Peak wind', Math.round(run.peak) + ' mph'], ['Closest', run.min > 1e8 ? 'None' : Math.round(run.min * 3.281).toLocaleString() + ' ft'], ['Score', s.toLocaleString()], ['Best', best.toLocaleString()]];
  if (lost) card('Vehicle lost', carId === 'meso' ? 'The mesonet has no armor. Record from a distance and drive away before it gets close.' : car.deployed || car.torn ? `The wind got past what the ${car.spec.name} can hold. Point the nose into the wind next time.` : 'You weren’t deployed when it hit. Stop earlier and give the spikes time to go in.', rows, 'Try again');
  else card(run.min < run.core * 1.25 ? 'Direct hit survived' : 'Close intercept', run.min < run.core * 1.25 ? `The ${tor.T.name.toLowerCase()} went right over you and you’re still here.` : 'You got close. Park on its path line for a direct hit.', rows, 'Next storm');
}
const pause = on => { if (mode !== 'play' || run.done) return; paused = on ?? !paused; if (paused) { quiet(); card('Paused', touch ? 'Drag the screen to look around.' : 'W A S D or arrows to drive, Space for the handbrake, E to deploy, C for camera, V for radar mode, drag to look around, R to flip back upright.', [], 'Resume'); } else $('#card').hidden = true; };
$('#again').onclick = () => paused ? pause(false) : start(); $('#leave').onclick = garage; $('#go').onclick = start; $('#pauseb').onclick = () => pause(); $('#camb').onclick = () => nextCam();
const CAMS = ['Chase camera', 'Tornado camera', 'Hood camera'], nextCam = () => { camMode = (camMode + 1) % 3; orbit.yaw = orbit.pitch = 0; say(CAMS[camMode], 1.2); };
const deploy = () => { if (mode !== 'play' || paused || run.done) return; const e = car.toggleDeploy(); if (e) say(e, 2); };
$('#deploy').onclick = e => { deploy(); e.currentTarget.blur(); };

// controls
const KEY = { KeyW: 'gas', ArrowUp: 'gas', KeyS: 'brake', ArrowDown: 'brake', KeyA: 'left', ArrowLeft: 'left', KeyD: 'right', ArrowRight: 'right', Space: 'hand' };
addEventListener('keydown', e => { if (mode !== 'play') return; if (KEY[e.code] && !paused && !run.done) { keys[KEY[e.code]] = true; e.preventDefault(); } if (e.repeat) return; if (e.code === 'KeyE' || e.code === 'KeyF') deploy(); if (e.code === 'KeyC') nextCam(); if (e.code === 'KeyV') setScope(scope === 'ref' ? 'vel' : 'ref'); if (e.code === 'Escape' || e.code === 'KeyP') pause(); if (e.code === 'KeyR') upright(); });
addEventListener('keyup', e => { if (KEY[e.code]) keys[KEY[e.code]] = false; });
addEventListener('blur', () => { for (const k in keys) keys[k] = false; }); document.addEventListener('visibilitychange', () => { if (document.hidden) pause(true); });
for (const b of document.querySelectorAll('#touch button')) { const k = b.dataset.k, set = on => { keys[k] = on; b.classList.toggle('held', on); }; b.onpointerdown = e => { e.preventDefault(); b.setPointerCapture(e.pointerId); set(true); }; b.onpointerup = b.onpointercancel = b.onlostpointercapture = () => set(false); b.oncontextmenu = e => e.preventDefault(); }
let drag; const cv = $('#view'); cv.onpointerdown = e => { drag = [e.clientX, e.clientY]; cv.setPointerCapture(e.pointerId); }; cv.onpointermove = e => { if (!drag) return; orbit.yaw -= (e.clientX - drag[0]) * .006; orbit.pitch = clamp(orbit.pitch + (e.clientY - drag[1]) * .004, -.25, .9); orbit.t = 0; drag = [e.clientX, e.clientY]; }; cv.onpointerup = cv.onpointercancel = () => { drag = null; };
function upright() { if (mode !== 'play' || run.done || car.speed > 3) return; const f = car.fwd, up = V(0, 1, 0).applyQuaternion(car.q).y; if (up > .7 || run.lost) return; car.q.setFromAxisAngle(V(0, 1, 0), Math.atan2(f.x, f.z)); car.pos.y = height(car.pos.x, car.pos.z) + 1.2; car.vel.set(0, 0, 0); car.om.set(0, 0, 0); }

// radar, compass and gauges
const setScope = m => { scope = m; for (const b of document.querySelectorAll('#modes button')) b.setAttribute('aria-pressed', b.dataset.m === m); radar.scan(tor, STORMS[tor.storm].rain, car.pos, scope, time); }; for (const b of document.querySelectorAll('#modes button')) b.onclick = () => { setScope(b.dataset.m); b.blur(); };
const ctx = id => $(id).getContext('2d'), scopeC = ctx('#scope'), compC = ctx('#compass'), dialC = ctx('#dial');
function radarHud(d) {
  if (radar.age(time) > 1.6 || radar.age(time) < 0) radar.scan(tor, STORMS[tor.storm].rain, car.pos, scope, time); radar.draw(scopeC, 440, tor, car.pos, car.fwd, ROAD_GAP, time);
  $('#dist').textContent = (d / MILE).toFixed(d < 1609 ? 2 : 1); const sx = Math.sin(tor.dir), cz = Math.cos(tor.dir), ax = car.pos.x - tor.x, az = car.pos.z - tor.z, al = ax * sx + az * cz, miss = Math.abs(ax * cz - az * sx), s = al / tor.v;
  $('#eta').textContent = al < 0 ? 'moving away' : miss < Math.max(45, torR() * 1.2) ? `reaches you in ${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}` : `misses by ${Math.round(miss * 3.281 / 50) * 50} ft`;
}
function compass() {                                       // north is up the road from where you start
  const c = compC, W = 640, H = 76, f = car.fwd, hd = Math.atan2(f.x, -f.z), px = a => { let q = a - hd; q = Math.atan2(Math.sin(q), Math.cos(q)); return W / 2 + q * 290; }; c.clearRect(0, 0, W, H); c.textAlign = 'center'; c.fillStyle = '#f1f1ec';
  for (let i = 0; i < 24; i++) { const x = px(i * Math.PI / 12), big = i % 6 === 0; if (x < 6 || x > W - 6) continue; c.globalAlpha = Math.min(1, Math.min(x, W - x) / 110); if (i % 3) c.fillRect(x - 1, 14, 2, 12); else { c.font = `${big ? 700 : 500} ${big ? 34 : 24}px BC,sans-serif`; c.fillText(['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'][i / 3], x, 34); } }
  const x = clamp(px(Math.atan2(tor.x - car.pos.x, -(tor.z - car.pos.z))), 16, W - 16); c.globalAlpha = 1; c.fillStyle = tor.down ? '#ff3b2e' : tor.form[3] > .3 ? '#ffe14a' : '#cfd6d6'; c.beginPath(); c.moveTo(x - 13, 46); c.lineTo(x + 13, 46); c.lineTo(x, 70); c.fill(); c.fillStyle = '#fff'; c.fillRect(W / 2 - 1.5, 0, 3, 10);
}
function dial() {
  const c = dialC, S = 400, o = S / 2, a0 = Math.PI * .75, a1 = Math.PI * 2.25, sp = Math.abs(car.speed) * MPH, rp = clamp(car.out.rpm / 4200, 0, 1), arc = (r, w, f, t, col) => { c.strokeStyle = col; c.lineWidth = w; c.beginPath(); c.arc(o, o, r, f, t); c.stroke(); }, at = v => a0 + (a1 - a0) * v; c.clearRect(0, 0, S, S);
  arc(178, 26, a0, a1, 'rgba(10,13,13,.62)'); arc(178, 26, a0, at(rp), rp > .86 ? '#e8382d' : '#f1f1ec'); arc(178, 26, at(.88), a1, 'rgba(211,39,29,.45)'); c.fillStyle = 'rgba(10,13,13,.62)'; c.beginPath(); c.arc(o, o, 158, 0, 7); c.fill();
  c.textAlign = 'center'; c.textBaseline = 'middle'; for (let v = 0; v <= 120; v += 10) { const a = at(v / 120), x = Math.cos(a), y = Math.sin(a), big = v % 20 === 0; c.strokeStyle = '#f1f1ec'; c.lineWidth = big ? 5 : 2; c.beginPath(); c.moveTo(o + x * 152, o + y * 152); c.lineTo(o + x * (big ? 136 : 143), o + y * (big ? 136 : 143)); c.stroke(); if (big) { c.fillStyle = '#c9cecb'; c.font = '500 24px BC,sans-serif'; c.fillText(v, o + x * 114, o + y * 114); } }
  const a = at(clamp(sp / 120, 0, 1)); c.strokeStyle = '#e8382d'; c.lineWidth = 7; c.beginPath(); c.moveTo(o + Math.cos(a) * 96, o + Math.sin(a) * 96); c.lineTo(o + Math.cos(a) * 150, o + Math.sin(a) * 150); c.stroke();
  c.fillStyle = '#fff'; c.font = '700 104px BC,sans-serif'; c.fillText(Math.round(sp), o, o - 2); c.font = '500 28px BC,sans-serif'; c.fillText('mph', o, o + 58); c.font = '700 48px BC,sans-serif'; c.fillText(car.out.gear, o, o + 122);
}

// one step of the world
let bolt = 4, acc = 0, wasSkid = 0;
function step(dt) {
  if (mode === 'play') tor.step(dt); else tor.spin += dt * .01; sync(); const d = Math.hypot(car.pos.x - tor.x, car.pos.z - tor.z);
  if (mode === 'play') {
    const i = car.input, v = car.speed, live = !run.done && !run.lost;
    const st = live ? (keys.left ? 1 : 0) - (keys.right ? 1 : 0) : 0; i.steer += clamp(st - i.steer, -dt * 4, dt * 4); if (!keys.brake) run.rev = Math.abs(v) < 1.2; i.gas = live && keys.gas ? 1 : live && keys.brake && run.rev ? -.6 : 0; i.brake = !live || keys.brake && !run.rev || keys.gas && v < -.6 ? 1 : 0; i.hand = live && keys.hand ? 1 : 0;
    acc += dt; let n = 0; while (acc >= 1 / 120 && n++ < 12) { windAt(car.pos.x, car.pos.z, car.wind); car.step(1 / 120); acc -= 1 / 120; } if (n >= 12) acc = 0; wind.copy(car.wind);
    for (const f of land.farms) { if (land.gone.has(f.id)) continue; const x = car.pos.x - f.x, z = car.pos.z - f.z, px = f.hx + 1.5 - Math.abs(x), pz = f.hz + 1.5 - Math.abs(z); if (px <= 0 || pz <= 0) continue; const nx = px < pz ? Math.sign(x) || 1 : 0, nz = nx ? 0 : Math.sign(z) || 1; car.pos.x += nx * px * (nx ? 1 : 0); car.pos.z += nz * pz * (nz ? 1 : 0); const k = car.vel.x * nx + car.vel.z * nz; if (k < 0) { car.vel.x -= k * nx * 1.2; car.vel.z -= k * nz * 1.2; if (k < -2) once('slam', clamp(-k / 14, .2, .9)); } }
    const w = Math.hypot(wind.x, wind.z) * MPH; run.t += dt; if (live) { run.peak = Math.max(run.peak, w); if (tor.down) run.min = Math.min(run.min, d); if (w > 60) run.score += (w - 60) ** 1.5 / 12 * dt * (car.deployed ? 2 : 1); }
    const s = car.out.state, up = car.pos.y - height(car.pos.x, car.pos.z); if (live && (s === 'Rolled over' || up > 3.2)) run.roll = (run.roll || 0) + dt; else if (live) run.roll = 0;
    if (live && (run.roll > 1.3)) { run.lost = .01; once('slam', 1); once('debris', .8); say(up > 3.2 ? 'You’re airborne' : 'You rolled', 2.5); } if (run.lost && !run.done) { run.lost += dt; if (run.lost > 3.2) finish(true); }
    if (live && run.min < run.core + 260 && (d > run.min + 420 || !tor.down && tor.phase !== 5)) finish(false); if (tor.down) run.core = Math.max(run.core || 0, torR()); if (live && d > 5200) { say('You lost that storm. A new one is building'); run.min = 1e9; spawnStorm(); }
    events(w, d, dt);
  } else { windAt(car.pos.x, car.pos.z, wind).multiplyScalar(.5); }
  bolt -= dt; if (bolt < 0) { bolt = 3 + Math.random() * 9; storm.u.fl.value.set((Math.random() - .3) * 2200, (Math.random() - .7) * 1800); storm.flashT = .5; if (mode === 'play') once('thunder', clamp(900 / d, .12, .7), clamp(d / 343, .3, 7), .85 + Math.random() * .3); }
  storm.flashT = Math.max(0, (storm.flashT || 0) - dt); storm.u.flash.value = storm.flashT > 0 ? Math.max(0, Math.sin(storm.flashT * 45)) * storm.flashT * 3 : 0;
  return d;
}
function events(w, d, dt) {
  const s = car.stage, was = run.stages, o = car.pos, H = car.spec.hull; let moving = 0;
  for (const k in s) { const a = was[k] ?? 0, b = s[k]; if (a !== b && b > 0 && b < 1) moving = 1; if (k === 'lower' && a === 0 && b > 0 && (carId === 'tiv2' || carId === 'd3')) once('air', .9); const land1 = k.startsWith('spikes') ? .55 : .92; if (k !== 'record' && a < land1 && b >= land1) { once(k.startsWith('spikes') ? 'spike' : 'slam', .9); for (let i = 0; i < 18; i++) { const q = i * .35; land.puff(o.x + Math.cos(q) * H.x * 1.2, height(o.x, o.z) + .1, o.z + Math.sin(q) * H.z, Math.cos(q) * 1.6, .5, Math.sin(q) * .8, .6); } } was[k] = b; }
  if (car.deployed && !run.said) { run.said = true; say('Locked down', 1.6); } if (!car.want) run.said = false; if (car.torn && !run.torn) { run.torn = true; once('slam', 1); say('Spikes torn out', 2.5); }
  const skid = Math.max(...car.wheels.map(x => x.slip)), sp = Math.abs(car.speed), rough = sp > 6 && Math.min(Math.abs(o.x - Math.round(o.x / ROAD_GAP) * ROAD_GAP), Math.abs(o.z - Math.round(o.z / ROAD_GAP) * ROAD_GAP)) > 5; wasSkid -= dt;
  if ((skid > .3 || rough) && wasSkid < 0) { wasSkid = .05; const f = car.fwd; land.puff(o.x - f.x * 2 + (Math.random() - .5) * 1.6, height(o.x, o.z) + .2, o.z - f.z * 2 + (Math.random() - .5) * 1.6, -f.x, .7, -f.z, .6 + sp * .015, 1.4); }
  const eng = carId === 'tiv2' || carId === 'd3' || carId === 'd2' ? 'diesel' : 'v8', r = car.out.rpm; loop(eng, run.lost ? 0 : .20 + .25 * Math.abs(car.input.gas), .62 + r / 2900); loop('hydraulic', moving * .5); loop('skid', skid > .35 && !rough ? .3 : 0);
  loop('breeze', clamp(w / 70, .05, .5) * (1 - ss(w, 60, 110))); loop('wind', ss(w, 45, 170) * .8, .85 + w / 700); loop('roar', clamp((torR() * 5 / Math.max(d, 1)) ** 1.1, 0, 1.1) * tor.power, .9);
}
function placeCamera(dt) {
  const o = view ? view.root.position : car.pos;
  if (mode === 'garage') { orbit.t += dt; const a = -.55 + orbit.yaw + Math.sin(time * .12) * .12, tall = innerWidth < innerHeight; cam.fov = tall ? 62 : 42; const r = tall ? 9.5 : 10; eye.set(o.x + Math.sin(-a) * r, 1.35 + orbit.pitch * 4, o.z + Math.cos(a) * r); eye.y = Math.max(eye.y, .5); look.set(o.x, 1.25, o.z); cam.position.copy(eye); cam.lookAt(look); cam.updateProjectionMatrix(); return; }
  orbit.t += dt; if (!drag && orbit.t > 2.5 && Math.abs(car.speed) > 3) { orbit.yaw *= 1 - dt * 2; orbit.pitch *= 1 - dt * 2; } const f = car.fwd, sp = Math.abs(car.speed), w = Math.hypot(wind.x, wind.z), tall = innerWidth < innerHeight, wantFov = (tall ? 72 : 55) + sp * .22; let h = Math.atan2(f.x, f.z);
  if (camMode === 1) h = Math.atan2(tor.x - o.x, tor.z - o.z); h += orbit.yaw; const r = camMode === 1 ? 9.5 : 8.6 + sp * .05, up = 2.7 + orbit.pitch * 7;
  if (camMode === 2) { cam.position.copy(V(0, car.spec.hull.top + .22, .5).applyQuaternion(view.root.quaternion).add(o)); look.set(cam.position.x + Math.sin(h) * 20, cam.position.y - orbit.pitch * 14 + .8, cam.position.z + Math.cos(h) * 20); }
  else { const sd = camMode === 1 ? (tall ? 1.9 : 3.6) : 0, g = V(o.x - Math.sin(h) * r - Math.cos(h) * sd, o.y + up, o.z - Math.cos(h) * r + Math.sin(h) * sd); if (!eye.lengthSq() || eye.distanceTo(g) > 60) eye.copy(g); else { eye.add(V().copy(car.vel).multiplyScalar(dt)); eye.lerp(g, 1 - Math.exp(-dt * 6)); } eye.y = Math.max(eye.y, height(eye.x, eye.z) + .7); cam.position.copy(eye); look.set(o.x + Math.sin(h) * 6 - Math.cos(h) * sd, o.y + 1.9 + (camMode === 1 ? 1.9 : .5), o.z + Math.cos(h) * 6 + Math.sin(h) * sd); }
  const sh = ss(w, 25, 95) * .06; cam.position.x += Math.sin(time * 31) * sh; cam.position.y += Math.sin(time * 37 + 1) * sh; if (Math.abs(cam.fov - wantFov) > .05) { cam.fov += (wantFov - cam.fov) * Math.min(1, dt * 4); cam.updateProjectionMatrix(); } cam.lookAt(look);
}
function hud(d, dt) {
  const w = Math.hypot(wind.x, wind.z) * MPH; $('#mph').textContent = Math.round(w); $('#windbar').style.width = clamp(w / 2.5, 0, 100) + '%'; $('#windbar').className = w > HOLD[carId][car.deployed ? 1 : 0] * .85 ? 'hot' : ''; $('#peak').textContent = run.peak > 60 ? `Peak ${Math.round(run.peak)}   Score ${Math.round(run.score).toLocaleString()}` : `Score ${Math.round(run.score).toLocaleString()}`; compass(); dial();
  const st = car.out.state, L = $('#dlabel'), t = st === 'Locked down' ? 'Locked down' : st === 'Deploying' ? 'Deploying' : st === 'Packing up' ? 'Packing up' : st === 'Sliding' && car.want ? 'Sliding' : st === 'Spikes torn out' ? 'Spikes torn out' : car.want && car.deployed ? 'Deployed' : 'Deploy'; if (L.textContent !== t) L.textContent = t; $('#deploy').classList.toggle('on', car.want);
  let now = ''; car.spec.stages.forEach(([k, n], i) => { const v = car.stage[k]; $('#steps').children[i].firstChild.style.width = v * 100 + '%'; if (car.want ? v < 1 && !now : v > 0) now = n; }); $('#step').textContent = now && car.busy ? now : car.want ? 'Hold on' : Math.abs(car.speed) > .6 ? 'Stop first' : touch ? 'Tap to anchor' : 'Press E to anchor';
  $('#phase').textContent = tor.phase === 5 ? `${tor.T.name} tornado`.replace(/^/, tor.size < .55 ? 'Young ' : '').replace(/Young \w[\w-]*/, 'Young') : PHASES[tor.phase]; $('#phase').className = tor.down ? 'hot' : ''; [...$('#life').children].forEach((e, i) => { e.className = i < Math.min(tor.phase, 5) ? 'on' : i === Math.min(tor.phase, 5) ? 'now' : ''; });
  if (say.t > 0) { say.t -= dt; if (say.t <= 0) $('#msg').style.opacity = 0; } radarHud(d);
}
let last = 0, rt = 0; const me = V();
function frame(now) {
  requestAnimationFrame(frame); const real = Math.min(.25, (now - last) / 1000 || .016), dt = Math.min(.05, real); last = now; if (!car) return; tune(real); let d = 0;
  if (!paused) { time += dt; d = step(dt); view?.pose(car); placeCamera(dt); if (mode === 'play' && (rt += dt) > .06) { hud(d, rt); rt = 0; }
    me.copy(view ? view.root.position : car.pos); const hit = land.update(time, dt, me, wind, mode === 'play' && tor.power > .4 && tor.shape.wind > 80 ? { x: tor.x, z: tor.z, r: torR() * 1.15 } : null);
    if (hit.length && mode === 'play') { const f = hit[0], q = Math.hypot(f.x - me.x, f.z - me.z); once('debris', clamp(260 / q, .05, .9), Math.min(2, q / 343)); for (const b of hit.slice(0, 4)) for (let i = 0; i < 9; i++) land.puff(b.x + (Math.random() - .5) * b.hx * 2, 3 + Math.random() * 5, b.z + (Math.random() - .5) * b.hz * 2, (Math.random() - .5) * 14, 5 + Math.random() * 8, (Math.random() - .5) * 14, 5, 3.5); }
    const under = tor.form[0] * ss(Math.hypot(me.x - tor.x, me.z - tor.z), 3600, 700); land.sun.intensity = 1.9 * (1 - .72 * under); land.hemi.intensity = 1.05 - .38 * under; scene.environmentIntensity = .75 - .35 * under; }
  const w = Math.hypot(wind.x, wind.z) * MPH; storm.f.dust.value = mode === 'play' ? ss(w, 95, 230) * .6 : 0; storm.f.expo.value = 1.05;
  storm.f.black.value = storm.fresh ? 1 : Math.max(0, storm.f.black.value - real * 2.5); storm.render(scene, cam, time);
}
const thumb = id => { const f = document.createElement('span'), i = new Image(); f.className = 'thumb'; i.alt = ''; i.src = new URL(`../img/${id}.webp`, import.meta.url).href; f.append(i, VEHICLES[id].name); return f; };
radio('#cars', Object.keys(VEHICLES).map(k => [k, thumb(k)]), carId, pickCar); radio('#storms', [['random', chip('Random')], ...Object.entries(STORMS).map(([k, v]) => [k, chip(v.name)])], kind, pickStorm); radio('#types', [['random', chip('Random', '<path d="M2 4h44"/><text x="24" y="28">?</text>')], ...Object.entries(TYPES).map(([k, v]) => [k, chip(v.name, outline(v))])], type, pickType);
$('#life').replaceChildren(...PHASES.slice(0, 6).map(() => document.createElement('i'))); note(); garage(); resize(); addEventListener('resize', resize); new ResizeObserver(frameView).observe($('.side')); document.querySelector('#cars [aria-checked=true]')?.scrollIntoView({ block: 'nearest', inline: 'center' }); await pickCar(carId); requestAnimationFrame(frame);
const hot = window.claude?.hot; hot?.snapshot?.(() => ({ playing: mode === 'play' && !run.done })); const boot = d => { if (d?.playing && view) start(); }; hot?.ready ? hot.ready(boot) : boot(hot?.data);   // an update of the page puts you back in a chase
window.mesocyclone = { get car() { return car; }, get tor() { return tor; }, get run() { return run; }, get level() { return level; }, repaint() { storm.repaint(); }, get fresh() { return storm.fresh; }, setScope, start, deploy, keys, step(s) { for (let i = 0; i < s * 60; i++) step(1 / 60); }, set cam(v) { camMode = v; }, orbit };
