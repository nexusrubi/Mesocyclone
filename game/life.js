// The life of one storm: cumulus towers, thunderstorm, rotation, wall cloud, funnel, tornado, rope-out, then it cycles.
import { TYPES, STORMS } from './storm.js';
export const PHASES = ['Cumulus towers', 'Thunderstorm', 'Rotation', 'Wall cloud', 'Funnel cloud', 'Tornado', 'Roping out'];
const between = (a, b) => a + Math.random() * (b - a), ease = x => { x = Math.min(1, Math.max(0, x)); return x * x * (3 - 2 * x); }, mix = (a, b, k) => a + (b - a) * k;
const pick = w => { let r = Math.random() * Object.values(w).reduce((a, b) => a + b); for (const k in w) if ((r -= w[k]) < 0) return k; return Object.keys(w)[0]; };
// tower, anvil, rain, rotation at the end of each phase, and how long the phase lasts (seconds)
const GOAL = [[.55, 0, .05, 0], [1, .85, .8, 0], [1, 1, 1, .5], [1, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, .55]], LEN = [[9, 15], [11, 17], [9, 22], [9, 20], [6, 14], [70, 170], [14, 24]];
const BABY = { rg: 2.5, rt: 26, pw: 1.6, bend: 34, turb: .14, deb: [30, 16], wind: 72, core: 17 };
export class Life {
  constructor(type = 'random', storm = 'random', mature = false) {
    this.want = type; this.storm = STORMS[storm] ? storm : pick({ classic: 5, lp: 2.5, hp: 2.5 }); this.x = this.z = this.dir = this.v = this.t = 0; this.spin = Math.random() * 6; this.seed = Math.random() * 9; this.form = [.2, 0, 0, 0]; this.touch = 0; this.power = 0; this.size = 0; this.cycle = 0; this.shape = { ...BABY, deb: [...BABY.deb] };
    this.newTornado(); this.enter(0); if (mature) this.mature();
  }
  newTornado() { this.type = TYPES[this.want] ? this.want : pick({ rope: 26, cone: 30, vee: 14, stove: 16, wedge: 14 }); this.T = TYPES[this.type]; this.strength = between(.86, 1.1); this.born = between(.02, .4); this.grow = between(14, 55); this.fizzle = Math.random() < .22; }
  enter(p) { this.phase = p; this.pt = 0; this.len = between(...LEN[p]); this.from = [...this.form]; this.size0 = this.size; this.touch0 = this.touch; this.onphase?.(p, this); }
  mature() { this.form = [1, 1, 1, 1]; this.born = this.size = this.touch = this.power = 1; this.enter(5); this.grow = 1; this.len = 400; this.shapeUp(); }
  shapeUp() { const e = ease(this.size), S = this.shape, T = this.T; for (const k of ['rg', 'rt', 'pw', 'bend', 'turb', 'wind', 'core']) S[k] = mix(BABY[k], T[k], e); S.wind *= mix(1, this.strength, e); S.deb = [mix(BABY.deb[0], T.deb[0], e), mix(BABY.deb[1], T.deb[1], e)]; if (this.phase === 6) S.bend += 85 * ease(this.pt / this.len); }
  step(dt) {
    this.t += dt; this.pt += dt; const k = this.pt / this.len, g = GOAL[this.phase]; for (let i = 0; i < 4; i++) this.form[i] = mix(this.from[i], g[i], ease(k)); this.spin += dt * .013 * this.form[3];
    if (this.phase === 4) { this.size = this.born; this.touch = ease(k) * .72; } else if (this.phase === 5) { this.touch = Math.min(1, this.touch + dt / 7); const w = .06 * Math.sin(this.t * .21 + this.seed); this.size = Math.min(1, Math.max(this.born, mix(this.born, 1, ease(this.pt / this.grow)) + w * ease(this.pt / 20))); }
    else if (this.phase === 6) { this.size = this.size0 * (1 - ease(k * 1.4)); this.touch = this.touch0 * (1 - ease((k - .45) / .55)); } else this.touch = Math.max(0, this.touch - dt / 5);
    // the dust whirl on the ground shows up before the funnel gets there
    this.power = ease((this.touch - .38) / .45) * mix(.55, 1, this.size); this.shapeUp();
    if (k >= 1) { if (this.phase < 4) this.enter(this.phase + 1); else if (this.phase === 4) { if (this.fizzle) { this.fizzle = false; this.lifted = true; this.enter(3); } else this.enter(5); } else if (this.phase === 5) this.enter(6); else { this.cycle++; this.newTornado(); this.enter(2); } }
    if (this.v) { this.dir += Math.sin(this.t * .13 + this.seed) * .010 * dt; this.x += Math.sin(this.dir) * this.v * dt; this.z += Math.cos(this.dir) * this.v * dt; }
  }
  get core() { return this.shape.core; }
  get down() { return this.phase >= 5 && this.power > .3; }
  // inflow toward the storm plus a counterclockwise vortex, strongest at the edge of the core
  wind(x, z, time, out) {
    const S = this.shape, dx = x - this.x, dz = z - this.z, r = Math.max(1, Math.hypot(dx, dz)), c = S.core, n = r < c ? r / c : (c / r) ** .85, v = S.wind / 2.237 * n * this.power, inn = r < c ? .1 : .42, f = Math.min(1, 1500 / r), gust = 1 + .10 * Math.sin(time * 2.7 + x * .02) + .06 * Math.sin(time * 6.1);
    const m = 9 * this.form[3] * Math.min(1, 900 / r) * Math.min(1, r / 300), sw = Math.sin(this.dir) * this.v * f * .5 * this.form[0], cw = Math.cos(this.dir) * this.v * f * .5 * this.form[0], a = v * inn + m;
    return out.set((dz / r * v - dx / r * a) * gust + sw + 2, 0, (-dx / r * v - dz / r * a) * gust + cw);
  }
}
