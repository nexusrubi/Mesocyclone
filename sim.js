// Vehicle physics: rigid body, suspension, tires, wind load, skirts and spikes. No graphics in here.
import { Vector3, Quaternion } from 'three';
import { height, normal, bump, onRoad } from './terrain.js';
const G = 9.81, RHO = 1.1, UP = new Vector3(0, 1, 0);
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
export const MPH = 2.23694;

export class Vehicle {
  constructor(spec, x = 0, z = 0, yaw = 0) {
    this.spec = spec; const h = spec.hull;
    this.com = new Vector3(0, .8, spec.comZ);              // centre of mass in model space
    this.q = new Quaternion().setFromAxisAngle(UP, yaw);
    this.pos = new Vector3(x, height(x, z) + spec.lift + .8, z);
    this.vel = new Vector3(); this.om = new Vector3();
    const w = 2 * h.x, l = 2 * h.z, t = h.top - h.bottom, m = spec.mass / 12;
    this.I = new Vector3(m * (l * l + t * t), m * (l * l + w * w), m * (w * w + t * t));
    // springs are sized from the static load on each axle, so it sits level
    const f = spec.wheels.filter(p => p[2] > 0), r = spec.wheels.filter(p => p[2] <= 0);
    const avg = a => a.reduce((s, p) => s + p[2], 0) / a.length, share = (spec.comZ - avg(r)) / (avg(f) - avg(r));
    this.sag = .17;                                        // how far the springs sit compressed at rest
    this.wheels = spec.wheels.map(p => {
      const load = spec.mass * G * (p[2] > 0 ? share / f.length : (1 - share) / r.length), k = load / this.sag;
      return { p, front: p[2] > 0, load, k, c: Math.sqrt(k * load / G), h: spec.lift, x: this.sag, spin: 0, n: 0, slip: 0 };
    });
    for (const a of this.wheels) a.mate = this.wheels.find(b => b.p[0] === -a.p[0] && b.p[2] === a.p[2]);   // joined by the anti-roll bar
    this.gear = 0; this.shift = 0; this.gas = 0; this.brk = 0;
    this.points = [];
    for (const [a, b] of [[1, .8], [1, 0], [1, -.8], [.6, 1], [.6, -1]]) for (const s of [1, -1]) this.points.push(new Vector3(s * a * h.x, h.bottom, b * h.z));
    for (const a of [1, -1]) for (const b of [.35, -.6]) this.points.push(new Vector3(a * h.x * .7, h.top, b * h.z));
    this.stage = Object.fromEntries(spec.stages.map(s => [s[0], 0]));
    this.want = false; this.anchors = []; this.torn = false;
    this.input = { gas: 0, brake: 0, steer: 0, hand: 0 };
    this.steer = 0; this.wind = new Vector3(); this.t = 0;
    this.out = { side: 0, lift: 0, seal: 0, state: 'driving', gear: 1, rpm: 800, air: false };
    this.F = new Vector3(); this.T = new Vector3();
  }
  get fwd() { return new Vector3(0, 0, 1).applyQuaternion(this.q); }
  get speed() { return this.vel.dot(this.fwd); }
  get deployed() { return Object.values(this.stage).every(v => v >= 1); }
  get busy() { return Object.values(this.stage).some(v => v > 0); }
  toWorld(v, o = new Vector3()) { return o.copy(v).sub(this.com).applyQuaternion(this.q).add(this.pos); }
  velAt(p, o = new Vector3()) { return o.copy(p).sub(this.pos).cross(this.om).negate().add(this.vel); }
  push(f, p) { this.F.add(f); this.T.add(new Vector3().copy(p).sub(this.pos).cross(f)); }

  // returns an error message if it can't start deploying
  toggleDeploy() {
    if (!this.want && this.vel.length() > 1.3) return 'Stop before you deploy';
    if (!this.want && this.out.air) return 'All wheels must be on the ground';
    this.want = !this.want; const c = this.wind.clone().applyQuaternion(this.q.clone().invert()).x; if (this.want) this.lead = Math.abs(c) > 9 ? -Math.sign(c) : 0;   // in a crosswind the windward flap goes first
    if (this.want) this.torn = false; return '';
  }
  runStages(dt) {
    const s = this.spec.stages; this.moving = this.want ? !this.deployed : this.busy;   // pump running: engine held near 2,000 rpm
    if (this.want) { for (const [k, , t] of s) if (this.stage[k] < 1) { this.stage[k] = Math.min(1, this.stage[k] + dt / t); break; } }
    else for (const [k, , t] of [...s].reverse()) if (this.stage[k] > 0) { this.stage[k] = Math.max(0, this.stage[k] - dt / (t * .7)); break; }
    const sk = Object.keys(this.stage).filter(k => k.startsWith('spikes')), sp = sk.length ? Math.min(...sk.map(k => this.stage[k])) : 0;
    if (sp < .95) this.anchors.length = 0;
    else if (this.want && !this.anchors.length && !this.torn) {
      const v = new Vector3();
      for (const k of this.spec.spikes) {                    // a spike only bites if its tip is really underground
        v.set(...k.dir).multiplyScalar(k.len).add(new Vector3(...k.p)); const tip = this.toWorld(v).clone();
        if (height(tip.x, tip.z) - tip.y > this.spec.depth * .3) this.anchors.push({ local: v.clone(), at: tip });
      }
    }
  }
  step(dt) {
    const S = this.spec, H = S.hull, m = S.mass, i = this.input, o = this.out;
    this.t += dt; this.runStages(dt);
    this.F.set(0, -m * G, 0); this.T.set(0, 0, 0);
    const locked = this.busy, v = this.speed, low = this.stage.lower ?? 0;
    const target = i.steer * clamp(.62 - Math.abs(v) * .012, .09, .62);
    const sr = (1.5 - Math.min(.7, Math.abs(v) * .025)) * dt; this.steer += clamp(target - this.steer, -sr, sr);
    this.gas += clamp((locked ? 0 : i.gas) - this.gas, -7 * dt, 4 * dt); this.brk += clamp((locked ? 1 : i.brake) - this.brk, -8 * dt, 5 * dt);
    const gas = this.gas, brake = this.brk, hand = locked ? 1 : i.hand;
    const reverse = gas < 0;
    // automatic gearbox: each gear has its own top speed, power follows engine revs, and drive drops during a shift
    const TOP = [.17, .30, .47, .70, 1.08], av = Math.abs(v); let r = av / (TOP[this.gear] * S.top); this.shift = Math.max(0, this.shift - dt);
    if (!this.shift) { if (r > .62 + .32 * Math.abs(gas) && this.gear < 4 && v > 0) { this.gear++; this.shift = .3; } else if (this.gear && av / (TOP[this.gear - 1] * S.top) < .50 + .28 * Math.abs(gas)) { this.gear--; this.shift = .18; } r = av / (TOP[this.gear] * S.top); }
    const rev = clamp(Math.max(r, .24 + .34 * Math.abs(gas) * Math.max(0, 1 - av / 7)), .2, 1.05), power = clamp(2.35 * rev - 1.35 * rev * rev, 0, 1.02);
    let drive = gas * Math.min(S.hp * 746 * .8 * power / Math.max(av, 2.4), m * 5.6) * (this.shift ? .3 : 1);
    if (Math.abs(gas) < .05 && av > 1 && !locked) drive -= Math.sign(v) * m * .28 * rev / (1 + this.gear * .45);   // engine braking
    if (v > S.top || (reverse && v < -9)) drive = 0;
    const ride = S.lift + (S.dropTo - S.lift) * low;

    // wheels
    const P = new Vector3(), n = new Vector3(), vp = new Vector3(), f = new Vector3(), s = new Vector3(), tmp = new Vector3();
    let grounded = 0, total = 0;
    for (const w of this.wheels) {
      this.toWorld(tmp.set(w.p[0], 0, w.p[2]), P);
      w.h = P.y - height(P.x, P.z) - bump(P.x, P.z); normal(P.x, P.z, n); this.velAt(P, vp);
      const x = ride + this.sag - w.h, up = vp.dot(n);
      // spring, stiffer rubber near full travel, damper softer going up than coming back, and anti-roll bar
      w.n = x > 0 && this.q.x ** 2 + this.q.z ** 2 < .4 ? clamp(w.k * x + (x > .3 ? w.k * 5 * (x - .3) : 0) - w.c * (up < 0 ? .75 : 1.15) * up + w.k * (w.front ? .45 : .3) * clamp(x - Math.max(w.mate.x, 0), -.15, .15), 0, w.load * 5) : 0; w.x = x;
      if (w.n > 0) { grounded++; total += w.n; }
      this.push(tmp.copy(n).multiplyScalar(w.n), P);
      const a = w.front ? this.steer : 0;
      f.set(Math.sin(a), 0, Math.cos(a)).applyQuaternion(this.q).addScaledVector(n, -n.dot(f)).normalize();
      s.crossVectors(n, f);
      const vl = vp.dot(f), vs = vp.dot(s), mu = (onRoad(P.x, P.z) ? .95 : .62) * clamp(1.07 - .07 * w.n / w.load, .75, 1.06), share = w.load / (m * G), mw = m * share;
      const rear = !w.front && hand;
      let Fl = drive * share - clamp(vl * mw * 2, -1, 1) * w.n * .013;
      if (brake || rear) Fl -= clamp(vl * mw / dt * .3, -mu * w.n * Math.max(brake * .9, rear), mu * w.n * Math.max(brake * .9, rear));
      const slip = vs / Math.max(Math.abs(vl), 2);
      let Fs = -Math.sign(vs) * Math.min(Math.abs(vs) * mw / dt * .3, mu * w.n * (1 - .16 * clamp(Math.abs(slip) / .1 / 4 - .35, 0, 1)) * Math.tanh(Math.abs(slip) / .1 + (locked ? 40 * Math.abs(vs) : 0))) * (rear && Math.abs(vl) > 3 ? .55 : 1);
      const want = Math.hypot(Fl, Fs), cap = mu * w.n;
      w.slip = want > cap * .98 ? Math.min(1, Math.abs(vs) / 4 + Math.abs(vl) * (brake || rear ? .1 : 0)) : 0;
      if (want > cap) { Fl *= cap / want; Fs *= cap / want; }
      this.push(f.multiplyScalar(Fl).addScaledVector(s, Fs), P.addScaledVector(n, .14));
      if (!(rear || brake > .9)) w.spin += vl * dt / S.radius;
    }

    // body or skirt touching the ground
    const kp = m * G / (this.points.length - 4) / .012, cp = .5 * Math.sqrt(kp * m / 10); let bodyLoad = 0;
    for (const p of this.points) {
      this.toWorld(p, P); const d = height(P.x, P.z) - P.y; if (d <= 0) continue;
      normal(P.x, P.z, n); this.velAt(P, vp); const vn = vp.dot(n);
      const N = clamp(kp * Math.min(d, .15) - cp * vn, 0, m * G * 3); bodyLoad += N;
      vp.addScaledVector(n, -vn); const sp = vp.length();
      const Ff = Math.min((onRoad(P.x, P.z) ? .85 : .62) * N, sp * m / 10 / dt * .3);
      this.push(tmp.copy(n).multiplyScalar(N).addScaledVector(vp, sp > 1e-5 ? -Ff / sp : 0), P);
    }

    // skirt gap decides how much wind gets underneath
    let gap = 0;
    const bottom = H.bottom;
    for (let k = 0; k < 10; k++) { this.toWorld(tmp.copy(this.points[k]).setY(S.skirt ? S.skirt - S.slide * (k === 6 || k === 7 ? this.stage.front : this.stage.sides) : bottom), P); gap += clamp(P.y - height(P.x, P.z), 0, .4) / 10; }
    o.gap = gap; o.seal = clamp(1 - (gap - .015) / .12, 0, 1);

    // wind and drag
    const inv = this.q.clone().invert(), rel = this.wind.clone().sub(this.vel), loc = rel.clone().applyQuaternion(inv), mag = rel.length();
    const q = .5 * RHO * mag;
    const air = new Vector3(q * S.area[0] * S.cd[0] * loc.x, q * S.area[1] * .9 * loc.y, q * S.area[2] * S.cd[1] * loc.z);
    const horiz = loc.x * loc.x + loc.z * loc.z * .55, cl = .55 + (S.sealedLift - .55) * o.seal;
    const lift = .5 * RHO * S.area[1] * cl * horiz;
    o.side = Math.hypot(air.x, air.z); o.lift = lift;
    this.push(air.applyQuaternion(this.q), this.toWorld(tmp.set(0, .95, .1), P));
    const hl = Math.hypot(loc.x, loc.z) || 1;                // lift acts nearer the windward edge, which is what flips cars
    this.push(new Vector3(0, lift, 0).applyQuaternion(this.q), this.toWorld(tmp.set(-loc.x / hl * H.x * .4, .8, S.comZ - loc.z / hl * H.z * .3), P));

    // spikes: stiff springs that tear out past their limit
    if (this.anchors.length) {
      const here = this.toWorld(new Vector3(0, 0, 0)), cap = S.hold * (onRoad(here.x, here.z) ? 1 : S.soft), k = cap / .035;
      let worst = 0;
      for (const a of this.anchors) {
        this.toWorld(a.local, P); this.velAt(P, vp); tmp.copy(a.at).sub(P).multiplyScalar(k);
        worst = Math.max(worst, tmp.length() / cap); tmp.addScaledVector(vp, -Math.sqrt(k * m) * .25); this.push(tmp, P);
      }
      o.strain = worst; if (worst > 1) { this.anchors.length = 0; this.torn = true; }
    } else o.strain = this.torn ? 1 : 0;

    // integrate
    this.vel.addScaledVector(this.F, dt / m); this.pos.addScaledVector(this.vel, dt);
    const T = this.T.applyQuaternion(inv), w = this.om.clone().applyQuaternion(inv), I = this.I;
    w.x += (T.x - (I.z - I.y) * w.y * w.z) / I.x * dt; w.y += (T.y - (I.x - I.z) * w.z * w.x) / I.y * dt; w.z += (T.z - (I.y - I.x) * w.x * w.y) / I.z * dt;
    w.multiplyScalar(1 - .25 * dt).clampLength(0, 12); this.om.copy(w).applyQuaternion(this.q);
    const a = this.om.length() * dt;
    if (a > 1e-9) this.q.premultiply(new Quaternion().setFromAxisAngle(tmp.copy(this.om).normalize(), a)).normalize();

    // readouts
    o.air = total + bodyLoad < m * G * .04; const up = new Vector3(0, 1, 0).applyQuaternion(this.q).y;
    const hs = Math.hypot(this.vel.x, this.vel.z);
    o.state = up < .5 ? 'Rolled over' : o.air ? 'Airborne' : locked && hs > .25 ? 'Sliding' : this.torn && this.want ? 'Spikes torn out' : this.deployed ? 'Locked down' : locked ? (this.want ? 'Deploying' : 'Packing up') : 'Driving';
    o.gear = v < -.5 ? 'R' : this.gear + 1;
    o.rpm += ((locked ? (this.moving ? 2000 : 850) : 700 + rev * 3200) - o.rpm) * Math.min(1, dt * 6);
  }
}

// Slowly ramps the wind until the vehicle moves 1.5 m, lifts or rolls. Used by the test button and the tests.
export class WindTest {
  constructor(car, rate = 12) { this.start = car.pos.clone(); this.mph = 0; this.rate = rate; this.done = false; this.result = ''; }
  step(car, dt) {
    if (this.done) return; this.mph += this.rate * dt;
    const moved = Math.hypot(car.pos.x - this.start.x, car.pos.z - this.start.z), up = new Vector3(0, 1, 0).applyQuaternion(car.q).y;
    const why = up < .6 ? 'rolled over' : car.pos.y - this.start.y > .6 ? 'was lifted' : moved > 1.5 ? 'was blown away' : '';
    if (why || this.mph >= 320) { this.done = true; this.why = why; this.result = why ? `${car.spec.name} ${why} at ${Math.round(this.mph)} mph` : `${car.spec.name} held all the way to 320 mph`; }
  }
}
