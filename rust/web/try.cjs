const { chromium } = require('playwright'); const http = require('http'), fs = require('fs'), path = require('path');
const root = '/tmp/claude-0/s/042782374113/scratchpad/site', out = '/tmp/claude-0/s/042782374113/scratchpad/n/';
const T = { html: 'text/html', js: 'text/javascript', wasm: 'application/wasm', jpg: 'image/jpeg', webp: 'image/webp' };
const miss = new Set(); let bytes = 0;
const srv = http.createServer((q, r) => { const f = path.join(root, decodeURIComponent(q.url.split('?')[0]).replace(/\/$/, '/index.html')); if (!fs.existsSync(f)) { miss.add(q.url); r.writeHead(404); return r.end(); } const d = fs.readFileSync(f); bytes += d.length; r.writeHead(200, { 'content-type': T[f.split('.').pop()] || 'application/octet-stream' }); r.end(d); }).listen(0);
(async () => {
  const t0 = Date.now(), t = () => ((Date.now() - t0) / 1000).toFixed(0) + 's', phone = /phone/.test(process.argv[2]);
  const b = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=native', '--use-angle=vulkan', '--ignore-gpu-blocklist', '--disable-vulkan-surface'] });
  const c = await b.newContext(phone ? { viewport: { width: 390, height: 760 }, hasTouch: true, isMobile: true } : { viewport: { width: +(process.env.W || 640), height: +(process.env.H || 360) } });
  const p = await c.newPage(); let logs = 0;
  p.on('console', m => { if (!/CommandQueue/.test(m.text()) && logs++ < 60) console.log(t(), m.type(), m.text().replace(/%c|color:[^;]*;?|background:[^;]*;?/g, '').slice(0, 900)); });
  p.on('pageerror', e => console.log(t(), 'PAGEERROR', String(e.message).slice(0, 700)));
  await p.addInitScript(() => {
    const d = GPUDevice.prototype.destroy; GPUDevice.prototype.destroy = function () { console.log('DESTROY ' + new Error().stack); return d.call(this); };
    const raf = window.requestAnimationFrame.bind(window); window.requestAnimationFrame = f => raf(t => { f(t); window.frames_ = (window.frames_ || 0) + 1; if (window.want) { window.want = false; try { window.shot = document.getElementById('game').toDataURL('image/png'); } catch (e) { window.shot = 'ERR ' + e.message; } } });
    const r = GPUAdapter.prototype.requestDevice; GPUAdapter.prototype.requestDevice = async function (o) { console.log('REQUEST'); const v = await r.call(this, o); v.addEventListener('uncapturederror', e => console.log('GPUERR ' + e.error.message)); v.lost.then(i => console.log('LOST ' + i.reason + ' ' + i.message)); return v; };
  });
  await p.goto(`http://127.0.0.1:${srv.address().port}/`);
  await p.screenshot({ path: out + 'menu.png' });
  if (process.argv[2] .startsWith('menu') ) { await b.close(); process.exit(); }
  await p.click('#go');
  const end = Date.now() + 1000 * (+process.argv[3] || 90); let n = 0;
  while (Date.now() < end) {
    await new Promise(r => setTimeout(r, 4000));
    const s = await Promise.race([p.evaluate(() => [getComputedStyle(document.getElementById('hud')).display, document.getElementById('sorryText').textContent, document.getElementById('phase').textContent]), new Promise(r => setTimeout(() => r('busy'), 5000))]).catch(e => 'lost: ' + e.message.slice(0, 200));
    if (n++ % 3 === 0 || s[1] && s !== 'busy') console.log(t(), JSON.stringify(s)); if (s[1] && s !== 'busy') break;
    if (s[0] === 'block') { await new Promise(r => setTimeout(r, 12000)); break; }
  }
  for (let k = 0; k < +(process.argv[4] || 1); k++) {
    await p.evaluate(() => { window.shot = null; window.want = true; }); const d = await p.waitForFunction(() => window.shot, null, { timeout: 100000, polling: 500 }).then(h => h.jsonValue()).catch(e => 'none ' + e.message.slice(0, 80));
    console.log(t(), d.slice(0, 40), await p.evaluate(() => window.frames_)); if (d.startsWith('data')) fs.writeFileSync(out + `frame${k}.png`, Buffer.from(d.split(',')[1], 'base64'));
    for (const a of (process.argv[5] || '').split(',').filter(Boolean)) await p.evaluate(a => document.querySelector(`[data-tap=${a}]`)?.click(), a); process.argv[5] = '';
    await new Promise(r => setTimeout(r, 15000));
  }
  await p.screenshot({ path: out + 'web.png', timeout: 150000 }).then(() => console.log(t(), 'picture taken')).catch(e => console.log('no picture', e.message.slice(0, 100)));
  console.log('missing', [...miss], 'MB served', bytes >> 20); await b.close(); process.exit();
})();
