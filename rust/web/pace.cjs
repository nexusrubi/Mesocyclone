// how long the game's own work takes per frame, without waiting for pictures
const { chromium } = require('playwright'); const http = require('http'), fs = require('fs'), path = require('path');
const root = '/tmp/claude-0/s/042782374113/scratchpad/site', T = { html: 'text/html', js: 'text/javascript', jpg: 'image/jpeg', webp: 'image/webp' }, miss = new Set();
const srv = http.createServer((q, r) => { const f = path.join(root, q.url.split('?')[0].replace(/\/$/, '/index.html')); if (!fs.existsSync(f)) { miss.add(q.url); r.writeHead(404); return r.end(); } r.writeHead(200, { 'content-type': T[f.split('.').pop()] || 'application/octet-stream' }); r.end(fs.readFileSync(f)); }).listen(0);
(async () => {
  const b = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=native', '--use-angle=vulkan', '--ignore-gpu-blocklist', '--disable-vulkan-surface'] });
  const p = await (await b.newContext({ viewport: { width: 160, height: 100 } })).newPage(); const t0 = Date.now(), t = () => ((Date.now() - t0) / 1000).toFixed(0) + 's';
  p.on('pageerror', e => console.log(t(), 'PAGEERROR', e.message.slice(0, 300))); p.on('console', m => { if (/GPUERR|ERROR|panick|PACE/.test(m.text())) console.log(t(), m.text().slice(0, 400)); });
  await p.addInitScript(() => { const raf = requestAnimationFrame.bind(window); let n = 0, sum = 0, worst = 0, last = performance.now();
    window.requestAnimationFrame = f => raf(x => { const a = performance.now(); f(x); const d = performance.now() - a; n++; sum += d; worst = Math.max(worst, d); if (n % 10 === 0) { console.log(`PACE frame ${n}: own ${(sum / 10).toFixed(0)} ms, worst ${worst.toFixed(0)}, wall ${((performance.now() - last) / 10).toFixed(0)}, mem ${(performance.memory?.usedJSHeapSize / 1e6).toFixed(0)}, ${document.getElementById('phase').textContent} ${document.getElementById('now').textContent} ${document.getElementById('mph').textContent}mph`); sum = worst = 0; last = performance.now(); } });
    const r = GPUAdapter.prototype.requestDevice; GPUAdapter.prototype.requestDevice = async function (o) { const v = await r.call(this, o); v.addEventListener('uncapturederror', e => console.log('GPUERR ' + e.error.message)); return v; }; });
  await p.goto(`http://127.0.0.1:${srv.address().port}/`); await p.evaluate(() => document.getElementById('go').click());
  setTimeout(() => p.evaluate(() => document.querySelector('[data-tap=storm]').click()).catch(() => 0), 45000);
  setTimeout(() => p.evaluate(() => document.querySelector('[data-tap=deploy]').click()).catch(() => 0), 60000);
  setTimeout(() => { console.log('missing', [...miss]); process.exit(); }, 1000 * (+process.argv[2] || 95));
})();
