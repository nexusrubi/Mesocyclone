import { Vehicle, WindTest, MPH } from '../sim.js'; import { VEHICLES } from '../vehicles.js';
const dt = 1 / 120; let bad = 0; const ok = (c, m) => { if (!c) { bad++; console.log('  FAIL', m); } };
const run = (c, s, f) => { for (let t = 0; t < s; t += dt) { f?.(c, t); c.step(dt); } };
const limit = (id, dep, side, x = 0) => { const c = new Vehicle(VEHICLES[id], x, 200); run(c, 2); if (dep) { c.toggleDeploy(); run(c, 21); } const w = new WindTest(c); while (!w.done) { w.step(c, dt); c.wind.set(side ? w.mph / MPH : 0, 0, side ? 0 : -w.mph / MPH); c.step(dt); } return (w.why ? '' : '>') + Math.round(w.mph) + (w.why ? ' ' + w.why.split(' ').pop() : ''); };
for (const id in VEHICLES) {
  const S = VEHICLES[id], c = new Vehicle(S, 0, 100); run(c, 3);
  ok(c.vel.length() < .05, id + ' settles'); const h = c.wheels.map(w => w.h); ok(Math.abs(h[0] - S.lift) < .03, id + ' ride height ' + h[0]);
  let t60 = 0; run(c, 40, (c, t) => { c.input.gas = 1; if (!t60 && c.speed * MPH > 60) t60 = t; }); const top = c.speed * MPH, drift = c.pos.x;
  ok(c.toggleDeploy(), id + ' refuses to deploy while moving');
  const z = c.pos.z; c.input.gas = 0; let stop = 0; run(c, 12, (c, t) => { c.input.brake = 1; if (!stop && c.speed < .3) stop = c.pos.z - z; });
  ok(stop > 0, id + ' stops'); c.input.brake = 0;
  const e = new Vehicle(S, 0, 0); run(e, 25, (e, t) => { e.input.gas = e.speed < 12 ? .6 : 0; e.input.steer = t > 6 ? 1 : 0; }); const up = 1 - 2 * (e.q.x ** 2 + e.q.z ** 2); ok(up > .9, id + ' stays upright in a turn');
  const d = new Vehicle(S, 0, 100); run(d, 2); d.toggleDeploy(); run(d, 21); ok(d.deployed, id + ' deploys'); ok(d.anchors.length === S.spikes.length, id + ` spikes in ${d.anchors.length}`); if (id !== 'meso') ok(d.out.seal > .8, id + ' seal ' + d.out.seal + ' gap ' + d.out.gap);
  const p = d.pos.clone(); d.input.gas = 1; run(d, 3); ok(p.distanceTo(d.pos) < .05, id + ' locked'); d.input.gas = 0; d.toggleDeploy(); run(d, 21); ok(!d.busy, id + ' retracts');
  console.log(id.padEnd(5), `0-60 ${t60.toFixed(1)}s  top ${top.toFixed(0)}mph  60+ stop ${stop.toFixed(0)}m  drift ${drift.toFixed(2)}`, '| road side-on: parked', limit(id, 0, 1), ', deployed', limit(id, 1, 1), ', nose-in', limit(id, 1, 0), '| field deployed', limit(id, 1, 1, 200));
}
console.log(bad ? bad + ' failures' : 'all passed'); process.exit(bad ? 1 : 0);
