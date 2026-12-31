// Real recordings, looped or fired once. Starts on the first tap or key press.
let ctx, master, vol = 1; let out; export const setVolume = v => { vol = v; if (out) out.gain.setTargetAtTime(v, ctx.currentTime, .05); };
const buf = {}, loops = {};
const NAMES = ['diesel', 'v8', 'wind', 'breeze', 'roar', 'hydraulic', 'skid', 'spike', 'slam', 'thunder', 'debris', 'air', 'step'];
export async function startSound() {
  if (ctx) { ctx.resume(); return; }
  const A = window.AudioContext || window.webkitAudioContext; if (!A) return; ctx = new A(); master = ctx.createDynamicsCompressor(); out = ctx.createGain(); out.gain.value = vol; master.connect(out).connect(ctx.destination);
  await Promise.all(NAMES.map(async n => { try { buf[n] = await ctx.decodeAudioData(await (await fetch(new URL(`../sounds/${n}.mp3`, import.meta.url))).arrayBuffer()); } catch (e) { console.warn('sound missing', n); } }));
}
export function loop(n, vol, rate = 1) {
  if (!buf[n]) return; let l = loops[n];
  if (!l) { const s = ctx.createBufferSource(), g = ctx.createGain(); s.buffer = buf[n]; s.loop = true; s.loopStart = .06; s.loopEnd = s.buffer.duration - .06; g.gain.value = 0; s.connect(g).connect(master); s.start(); l = loops[n] = { s, g }; }
  l.g.gain.setTargetAtTime(vol, ctx.currentTime, .12); l.s.playbackRate.setTargetAtTime(rate, ctx.currentTime, .08);
}
export function once(n, vol = 1, delay = 0, rate = 1) { if (!buf[n]) return; const s = ctx.createBufferSource(), g = ctx.createGain(); s.buffer = buf[n]; s.playbackRate.value = rate; g.gain.value = vol; s.connect(g).connect(master); s.start(ctx.currentTime + delay); }
export const quiet = () => { if (!ctx) return; for (const k in loops) loops[k].g.gain.setTargetAtTime(0, ctx.currentTime, .15); };
