// Ground shape and surface type. Shared by the physics and the graphics.
export const ROAD_GAP = 800, ROAD_HALF = 4.2;
const smooth = (a, b, x) => { x = Math.min(1, Math.max(0, (x - a) / (b - a))); return x * x * (3 - 2 * x); };
const toLine = v => Math.abs(v - Math.round(v / ROAD_GAP) * ROAD_GAP);
export const roadDist = (x, z) => Math.min(toLine(x), toLine(z));
export function height(x, z) {
  const hills = 3.2 * Math.sin(x * .0113 + 1) * Math.cos(z * .0097) + 1.8 * Math.sin(x * .021 - z * .017) + .35 * Math.sin(z * .06 + x * .043);
  return hills * smooth(7, 110, roadDist(x, z));
}
// small ruts and clods off the pavement; the suspension feels these
export const bump = (x, z) => { const k = smooth(4.6, 7.5, roadDist(x, z)); return k && k * (.032 * Math.sin(x * 1.9 + z * .7) * Math.sin(z * 2.3 - x * .4) + .018 * Math.sin(x * 4.1 - z) * Math.sin(z * 3.7)); };
export function normal(x, z, out) {
  const e = .5;
  return out.set(height(x - e, z) - height(x + e, z), 2 * e, height(x, z - e) - height(x, z + e)).normalize();
}
export const onRoad = (x, z) => roadDist(x, z) < ROAD_HALF;
