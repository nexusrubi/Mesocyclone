// Hydraulic ground spikes: red sleeve slides out first, then the chrome rod, then a steel stake goes into the ground.
import * as T from 'three';
const M = (color, metalness, roughness) => new T.MeshStandardMaterial({ color, metalness, roughness });
const red = M(0xa3140f, .25, .42), chrome = M(0xe4e8ea, 1, .14), steel = M(0xc9cfd4, .95, .26), white = M(0xd8d2c8, .05, .55), black = M(0x17181a, .5, .55);
const cyl = (a, b, h, y, m, s = 24) => { const o = new T.Mesh(new T.CylinderGeometry(a, b, h, s).translate(0, y, 0), m); o.castShadow = o.receiveShadow = true; return o; };
export function makeRam(k) {
  const R = k.r, off = k.off ?? 0, g = new T.Group(), sleeve = new T.Group(), rod = cyl(R * .52, R * .52, 1, .5, chrome), stake = new T.Group();
  // sleeve: origin at its lower end
  sleeve.add(cyl(R, R, .5, .25, red), cyl(R * 1.18, R * 1.18, .07, .035, black), cyl(R * 1.1, R * 1.1, .03, .1, steel)); if (k.stripes) for (let i = 0; i < 4; i++) sleeve.add(cyl(R * 1.02, R * 1.02, .032, .16 + i * .064, white));
  // stake: origin at the point
  const L = .2; stake.add(cyl(R * .74, .008, L, L / 2, steel), cyl(R * .74, R * .74, .1, L + .05, steel), cyl(R * .95, R * .95, .05, L + .12, black, 6));
  g.add(sleeve, rod, stake); g.position.set(...k.p); g.quaternion.setFromUnitVectors(new T.Vector3(0, -1, 0), new T.Vector3(...k.dir));
  g.userData.set = v => {
    const e = k.len * T.MathUtils.smootherstep(v, .05, 1), s = Math.min(e, k.sleeve), top = -e + .3;
    sleeve.position.y = off - s; stake.position.y = -e - .02; rod.position.y = top - .04; rod.scale.y = Math.max(.01, off - s - top + .1); rod.visible = off - s > top; stake.visible = e > .02 || !k.hide;
  };
  g.userData.set(0); return g;
}
