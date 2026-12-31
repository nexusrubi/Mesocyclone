// Runs many storms from first cloud to rope-out. usage: node test/life.test.mjs
import { Life } from '../game/life.js'; import { Vector3 } from 'three';
const N = 200, first = [], types = {}, storms = {}, born = []; let lifts = 0, bad = 0; const w = new Vector3();
for (let i = 0; i < N; i++) { const L = new Life(), seen = []; let rot = 0, down = 0; L.onphase = p => { seen.push(p); if (p === 3 && L.lifted) { lifts++; L.lifted = false; } }; storms[L.storm] = (storms[L.storm] || 0) + 1; const ty = L.type; types[ty] = (types[ty] || 0) + 1;
  while (L.cycle < 1 && L.t < 900) { L.step(1 / 20); L.wind(60, 60, L.t, w); if (![w.x, w.z, L.shape.rg, L.power].every(Number.isFinite)) bad++; if (L.form[3] > .02 && L.form[0] < .95) rot++; if (L.phase === 5 && !down) { down = L.t; born.push(L.size); } if (L.phase < 4 && L.power > .01 && L.pt > 2) bad++; /* a lifted funnel gets 2 s for its dust to fade */ }
  if (!down || seen[0] !== 1 || L.cycle < 1 || rot) bad++; first.push(down); }
first.sort((a, b) => a - b); born.sort((a, b) => a - b); console.log('problems', bad, '| touchdown after', first[0].toFixed(0), 'to', first.at(-1).toFixed(0), 's, middle', first[N / 2].toFixed(0), '| starting size', born[0].toFixed(2), 'to', born.at(-1).toFixed(2), '| funnels that lifted first', lifts, '|', JSON.stringify(types), JSON.stringify(storms)); process.exit(bad ? 1 : 0);
