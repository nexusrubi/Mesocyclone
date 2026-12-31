// node video/render.cjs OUTDIR from to [step]   draws frames with headless Chromium
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path');
const root = path.join(__dirname, '..'), [out, a, b, st = 1] = process.argv.slice(2); fs.mkdirSync(out, { recursive: true });
const srv = http.createServer((q, r) => { const p = path.join(root, decodeURIComponent(q.url.split('?')[0])); if (!p.startsWith(root) || !fs.existsSync(p)) { r.statusCode = 404; return r.end(); } r.setHeader('content-type', { '.js': 'text/javascript', '.html': 'text/html' }[path.extname(p)] || 'application/octet-stream'); fs.createReadStream(p).pipe(r); }).listen(0, '127.0.0.1', async () => {
  const br = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] }), pg = await br.newPage({ viewport: { width: 1280, height: 720 } });
  pg.on('console', m => { if (!/ReadPixels/.test(m.text())) console.log(m.text().slice(0, 600)); }); pg.on('pageerror', e => { console.log('ERR', e.message); });
  await pg.goto(`http://127.0.0.1:${srv.address().port}/video/index.html`); await pg.waitForFunction(() => document.title === 'ready', null, { timeout: 180000 });
  const film = await pg.evaluate(() => window.film); fs.writeFileSync(path.join(out, 'film.json'), JSON.stringify(film)); const end = Math.min(+b || film.n, film.n); console.log('frames', film.n); const t = Date.now(); let k = 0;
  const list = a.includes(',') ? a.split(',').map(Number) : null;
  for (let i = list ? 0 : +a; i < (list ? list.length : end); i += +st) { const n = list ? list[i] : i; await pg.evaluate(n => draw(n), n); await pg.screenshot({ path: path.join(out, String(n).padStart(5, '0') + '.jpg'), type: 'jpeg', quality: 94 }); k++; }
  console.log('sec/frame', ((Date.now() - t) / 1000 / k).toFixed(2)); await br.close(); srv.close();
});
