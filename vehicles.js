// Every tunable number for each vehicle. +Z is forward, +X is the vehicle's left, metres / kg / newtons.
// "sourced" = found in research. "tuned" = chosen for gameplay, change freely.
const four = (x, y, f, r) => [[x, y, f], [-x, y, f], [x, y, r], [-x, y, r]];
export const VEHICLES = {
  d1: {
    name: 'Dominator 1', model: 'd1.glb', base: '2007 Chevy Tahoe',
    how: 'Hydraulics drop the whole body until the rubber skirt seals on the ground. It has no spikes, so strong wind can slide it.',
    mass: 3630 /* sourced */, hp: 320, top: 49, comZ: .1,
    wheels: four(.76, .4, 1.78, -1.58), radius: .4,
    hull: { x: 1.1, z: 2.85, bottom: .09, top: 2.05 }, lift: .13, dropTo: -.35,
    area: [11.5, 13, 4.3], cd: [.72, .5], stages: [['lower', 'Hydraulics down', 3.5]],
    spikes: [], sealedLift: 0,
  },
  d2: {
    name: 'Dominator 2', model: 'd2.glb', base: '2011 GMC Yukon XL',
    how: 'Hydraulics drop the body to the ground, then spikes punch 4 to 5 inches in. They bite best on pavement.',
    mass: 4100, hp: 352, top: 51, comZ: 0,
    wheels: four(.92, .47, 1.61, -1.66), radius: .47,
    hull: { x: 1.2, z: 2.85, bottom: .13, top: 2.05 }, lift: .1, dropTo: -.4,
    area: [11.5, 13.5, 4.5], cd: [.7, .45], stages: [['lower', 'Hydraulics down', 3], ['spikes', 'Ground spikes', 1.5]],
    spikes: [[.95, .2, 2.2], [-.95, .2, 2.2], [.95, .2, -2.3], [-.95, .2, -2.3]].map(p => ({ p, dir: [0, -1, 0], len: .33 })),
    depth: .12 /* sourced: 4-5 in */, hold: 8000, soft: .65, sealedLift: -.02,
  },
  d3: {
    name: 'Dominator 3', model: 'd3.glb', base: 'Ford F-350 Super Duty',
    how: 'Air suspension dumps, the body sits on its skirt, then hydraulic spikes anchor it.',
    mass: 4990 /* sourced: 11,000 lb */, hp: 400, top: 47, comZ: .1,
    wheels: four(.84, .43, 1.97, -1.79), radius: .43,
    hull: { x: 1.38, z: 3.15, bottom: .1, top: 2.15 }, lift: .14, dropTo: -.4,
    area: [13.2, 16, 5.3], cd: [.7, .5], stages: [['lower', 'Air bags dump', 2.5], ['spikes', 'Ground spikes', 1.5]],
    spikes: [[1.05, .2, 2.7], [-1.05, .2, 2.7], [1.05, .2, -2.6], [-1.05, .2, -2.6]].map(p => ({ p, dir: [0, -1, 0], len: .4 })),
    depth: .2, hold: 12500, soft: .75, sealedLift: -.03,
  },
  tiv2: {
    name: 'TIV 2', model: 'tiv2.glb', base: 'Dodge Ram 3500, six wheels',
    how: 'Air bags dump, side flaps drop, then the front flap. Side spikes go in one after the other, rear spikes last.',
    mass: 6486 /* 14,300 lb, from the player's notes */, hp: 625, top: 45 /* sourced: over 100 mph */, comZ: -.6,
    wheels: [[.9, .47, 2], [-.9, .47, 2], [-1.04, .47, -1.44], [-.73, .47, -1.44], [-1.04, .47, -2.46], [-.73, .47, -2.46], [1.04, .47, -1.44], [.73, .47, -1.44], [1.04, .47, -2.46], [.73, .47, -2.46]], radius: .47,
    hull: { x: 1.2, z: 3.2, bottom: .3, top: 2.3 }, lift: .02, dropTo: -.13, skirt: .45, slide: .325,
    // order from the player's notes: air bags, both side flaps, front flap, one side spike, the other, rear pair
    area: [14, 16, 5.6], cd: [.85, .65], stages: [['lower', 'Air bags', 1.8], ['sides', 'Side flaps', 1.3], ['front', 'Front flap', 1.3], ['spikes1', 'Left spike', .9], ['spikes2', 'Right spike', .9], ['spikes3', 'Rear spikes', 1]],
    parts: { Left_flap: ['sides', [.133, -.325, 0], 1], Right_flap: ['sides', [-.133, -.325, 0], -1], Front_flap: ['front', [0, -.325, .1235]] },
    spikes: [[1, 1], [-1, 1], [1, 0], [-1, 0]].map(([x, front]) => front
      ? { p: [x * 1.38, .61, 1.692], dir: [x * .41, -.910, .06], len: 1.5, r: .034, stage: x > 0 ? 'spikes1' : 'spikes2', node: x > 0 ? 'Left_spike' : 'Right_spike' }
      : { p: [x * .76, .37, -3.302], dir: [x * .5, -.86, -.04], len: 1.3, sleeve: .16, r: .047, stage: 'spikes3', hide: true, ram: true }),
    depth: .9 /* 36 to 40 in, from the player's notes */, hold: 25000, soft: 1.1, sealedLift: .06,
  },
  meso: {
    name: 'Mobile mesonet', model: 'mesonet.glb', base: 'Pickup with your instrument rack',
    how: 'Not armored. Park it, record wind and pressure, then leave before the tornado arrives.',
    mass: 2700, hp: 390, top: 54, comZ: .15,
    wheels: four(.84, .4, 1.85, -1.75), radius: .4,
    hull: { x: .95, z: 2.8, bottom: .38, top: 1.9 }, lift: 0, dropTo: 0,
    area: [9.5, 10.5, 3.6], cd: [.95, .6], stages: [['record', 'Instruments recording', 1.5]],
    spikes: [], sealedLift: .55,
  },
};
