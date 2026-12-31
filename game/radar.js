// Mobile radar: reflectivity and storm velocity, swept in polar gates like the real thing.
const DBZ = [[8, '#3c8f9c'], [15, '#2f6fb0'], [21, '#1fa34a'], [28, '#17803a'], [34, '#0f5c2a'], [39, '#e3d13a'], [44, '#d99a26'], [49, '#e0402c'], [55, '#b01d1d'], [60, '#c437b5']];
const VEL = [[-42, '#8ff0f7'], [-30, '#39e06a'], [-20, '#1fae45'], [-11, '#17803a'], [-4, '#2c5a3a'], [4, '#5d5552'], [11, '#6e2f2b'], [20, '#a32a22'], [30, '#dc3a2a'], [99, '#ff9d7a']];
const hex = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16)), D = DBZ.map(([v, c]) => [v, hex(c)]), W = VEL.map(([v, c]) => [v, hex(c)]), hash = (a, b) => { const s = Math.sin(a * 127.1 + b * 311.7) * 43758.5453; return s - Math.floor(s); };
export const RANGE = 3600;
export function echo(L, rain, x, z) {                        // x z = metres from the tornado
  const [tower, , wet, rot] = L.form, rl = Math.hypot(rain[0], rain[1]), ux = rain[0] / rl, uz = rain[1] / rl, a = x * ux + z * uz, b = x * uz - z * ux, r = Math.hypot(x, z);
  const c = (a - rl * .72) / (rain[2] * 1.25), w = b / (rain[2] * .78), core = 66 * Math.min(1, .55 + rain[3] * .45) * Math.exp(-(c * c + w * w) * 1.05) * wet, young = 40 * tower * (1 - wet) * Math.exp(-((r / 700) ** 2));
  // hook: a band that peels off the rain and curls around the back of the rotation
  let d = Math.atan2(-b, a); if (d < -.5) d += Math.PI * 2; const R = 640 - 105 * d, hook = d < 4.9 ? 53 * Math.exp(-(((r - R) / (150 - 14 * d)) ** 2)) * (1 - .06 * d) * Math.max(0, rot * 1.6 - .6) : 0;
  const hole = 1 - .8 * rot * Math.exp(-((r / 330) ** 2)), ball = 60 * L.power * Math.exp(-((r / (70 + L.shape.deb[0] * .7)) ** 2)); return Math.max(Math.max(core * hole, young), hook, ball);
}
const S = 200, cv = document.createElement('canvas'); cv.width = cv.height = S; const cx = cv.getContext('2d'), img = cx.createImageData(S, S); const at = { x: 0, z: 0, t: -9 };
export function scan(L, rain, car, mode, now) {              // repaints the north-up picture around the car
  at.x = car.x; at.z = car.z; at.t = now; const px = img.data, m = RANGE * 2 / S;
  for (let j = 0, i = 0; j < S; j++) for (let k = 0; k < S; k++, i += 4) {
    const X = (k + .5 - S / 2) * m, Z = (j + .5 - S / 2) * m, rr = Math.hypot(X, Z), g = Math.floor(rr / 62), t = Math.floor(Math.atan2(Z, X) * 57.3 / 2.2), R = (g + .5) * 62, A = (t + .5) * 2.2 / 57.3, wx = Math.cos(A) * R, wz = Math.sin(A) * R; px[i + 3] = 0; if (rr > RANGE) continue;
    const x = car.x + wx - L.x, z = car.z + wz - L.z, e = echo(L, rain, x, z) + (hash(g, t) - .5) * 7; if (e < 8) continue; let c;
    if (mode === 'vel') { const r = Math.max(1, Math.hypot(x, z)), mr = 330, q = r < mr ? r / mr : (mr / r) ** .8, s = 34 * L.form[3] * q + L.power * L.shape.wind / 2.237 * Math.min(1, L.core * 1.4 / r), u = (z / r * s * wx - x / r * s * wz) / R + (hash(t, g) - .5) * 4; c = (W.find(w => u < w[0]) ?? W.at(-1))[1]; }
    else { c = D[0][1]; for (const q of D) if (e >= q[0]) c = q[1]; } px[i] = c[0]; px[i + 1] = c[1]; px[i + 2] = c[2]; px[i + 3] = 235;
  }
  cx.putImageData(img, 0, 0);
}
export const age = now => now - at.t;
export function draw(c, size, L, car, fwd, roadGap, now) {
  const o = size / 2, k = o / RANGE, l = Math.hypot(fwd.x, fwd.z) || 1, fx = fwd.x / l, fz = fwd.z / l, to = (x, z) => { const a = x - car.x, b = z - car.z; return [o + (a * -fz + b * fx) * k, o - (a * fx + b * fz) * k]; };
  c.clearRect(0, 0, size, size); c.save(); c.beginPath(); c.arc(o, o, o - 1, 0, 7); c.clip(); c.fillStyle = '#0b0f10'; c.fillRect(0, 0, size, size);
  const p0 = to(at.x, at.z); c.save(); c.translate(...p0); c.transform(-fz, -fx, fx, -fz, 0, 0); c.imageSmoothingEnabled = false; c.drawImage(cv, -o, -o, size, size); c.restore();
  c.strokeStyle = 'rgba(255,255,255,.30)'; c.lineWidth = 2; const gx = Math.round(car.x / roadGap), gz = Math.round(car.z / roadGap); c.beginPath(); for (let i = -5; i <= 5; i++) { const X = (gx + i) * roadGap, Z = (gz + i) * roadGap; c.moveTo(...to(X, car.z - 6000)); c.lineTo(...to(X, car.z + 6000)); c.moveTo(...to(car.x - 6000, Z)); c.lineTo(...to(car.x + 6000, Z)); } c.stroke();
  const sw = now * 2.4; c.strokeStyle = 'rgba(255,255,255,.35)'; c.beginPath(); c.moveTo(o, o); c.lineTo(o + Math.cos(sw) * o, o + Math.sin(sw) * o); c.stroke();
  const p = to(L.x, L.z), q = to(L.x + Math.sin(L.dir) * 3400, L.z + Math.cos(L.dir) * 3400); c.strokeStyle = '#fff'; c.lineWidth = 3; c.setLineDash([10, 8]); c.beginPath(); c.moveTo(...p); c.lineTo(...q); c.stroke(); c.setLineDash([]);
  if (L.form[3] > .3) { const e = Math.hypot(p[0] - o, p[1] - o), m = e > o - 18 ? (o - 18) / e : 1, x = o + (p[0] - o) * m, y = o + (p[1] - o) * m; c.lineWidth = 4; if (L.down) { c.fillStyle = '#ff3b2e'; c.strokeStyle = '#fff'; c.beginPath(); c.moveTo(x - 14, y - 12); c.lineTo(x + 14, y - 12); c.lineTo(x, y + 15); c.closePath(); c.fill(); c.stroke(); } else { c.strokeStyle = '#ffe14a'; c.beginPath(); c.arc(x, y, 15, 0, 7); c.stroke(); } }
  c.fillStyle = '#fff'; c.strokeStyle = '#000'; c.lineWidth = 2; c.beginPath(); c.moveTo(o, o - 16); c.lineTo(o + 11, o + 12); c.lineTo(o, o + 5); c.lineTo(o - 11, o + 12); c.closePath(); c.fill(); c.stroke(); c.restore();
}
