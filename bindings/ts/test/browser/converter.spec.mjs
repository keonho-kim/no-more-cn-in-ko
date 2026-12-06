import { test, expect } from '@playwright/test';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';

let server;
let url;
let assetRequests = 0;
let failNext = false;
test.beforeAll(async () => {
  const script = await readFile(new URL('../../dist/index.js', import.meta.url));
  const internal = await readFile(new URL('../../dist/internal.js', import.meta.url));
  const gzip = await readFile(new URL('../../converter.wasm.gz', import.meta.url));
  server = createServer((req, res) => {
    if (req.url === '/converter.wasm.gz') {
      assetRequests++;
      if (failNext) { failNext = false; return res.writeHead(503).end(); }
    }
    const routes = {
      '/': ['text/html', '<!doctype html><html lang="ko"><title>WASM test</title></html>'],
      '/dist/index.js': ['text/javascript', script],
      '/dist/internal.js': ['text/javascript', internal],
      '/converter.wasm.gz': ['application/octet-stream', gzip],
    };
    const route = routes[req.url];
    if (!route) return res.writeHead(404).end();
    res.writeHead(200, { 'Content-Type': route[0] }).end(route[1]);
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  url = `http://127.0.0.1:${server.address().port}`;
});
test.afterAll(async () => { if (server) await new Promise(resolve => server.close(resolve)); });

test('browser requires only convert and loads WASM once on demand', async ({ page }) => {
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  assetRequests = 0;
  await page.goto(url);
  expect(await page.evaluate(async () => (await import('/dist/index.js')).convert(''))).toBe('');
  expect(assetRequests).toBe(0);
  const result = await page.evaluate(async () => {
    const hanja = await import('/dist/index.js');
    const text = '學校 音乐 娱乐 😀';
    const results = await Promise.all(Array.from({length: 32}, () => hanja.convert(text)));
    const longText = '한국어로 學校와 音乐, 娱乐을 說明합니다. 😀\n';
    const longResult = await hanja.convert(longText.repeat(128));
    if (longResult !== (await hanja.convert(longText)).repeat(128)) throw new Error('long conversion mismatch');
    for (const bad of ['\ud800', '한'.repeat(1500) + '\udc00']) {
      let rejected = false;
      try { await hanja.convert(bad); } catch (e) { rejected = e instanceof TypeError; }
      if (!rejected) throw new Error('invalid UTF-16 accepted');
    }
    return { keys: Object.keys(hanja), results };
  });
  expect(result.keys).toEqual(['convert']);
  expect(result.results).toEqual(Array(32).fill('학교 음악 오락 😀'));
  expect(assetRequests).toBe(1);
  expect(errors).toEqual([]);
});

test('browser retries a failed first load through the same convert function', async ({ page }) => {
  assetRequests = 0;
  failNext = true;
  await page.goto(url);
  const result = await page.evaluate(async () => {
    const hanja = await import('/dist/index.js');
    let error = '';
    try { await hanja.convert('大'); } catch (e) { error = e.message; }
    return [error, await hanja.convert('大')];
  });
  expect(result[0]).toContain('HTTP 503');
  expect(result[1]).toBe('대');
  expect(assetRequests).toBe(2);
});
