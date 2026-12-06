import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { gunzipSync } from 'node:zlib';
import * as hanja from 'no-more-cn-in-ko';
import { createEngine, sharedConvert } from '../dist/internal.js';

const bytes = gunzipSync(await readFile(new URL('../converter.wasm.gz', import.meta.url)));
const fixtures = JSON.parse(await readFile(new URL('../../../tests/fixtures.json', import.meta.url), 'utf8'));

test('public API exports only convert, initializes automatically, and matches fixtures', async () => {
  assert.deepEqual(Object.keys(hanja), ['convert']);
  const module = await WebAssembly.compile(bytes);
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  const outputs = await Promise.all(fixtures.map(f => hanja.convert(f.input)));
  assert.deepEqual(outputs, fixtures.map(f => f.output));
  assert.equal(await hanja.convert('\ufeff大'), '\ufeff대');
  await assert.rejects(hanja.convert('\ud800'), /surrogate/);
  assert.equal(await hanja.convert('大'), '대');
});

test('concurrent first calls share one lazy initialization', async () => {
  let calls = 0;
  const gate = Promise.withResolvers();
  const convert = sharedConvert(async () => { calls++; await gate.promise; return bytes; });
  assert.equal(await convert(''), '');
  assert.equal(calls, 0);
  const results = Array.from({length: 32}, () => convert('學校 音乐 娱乐'));
  assert.equal(calls, 1);
  gate.resolve();
  assert.deepEqual(await Promise.all(results), Array(32).fill('학교 음악 오락'));
  assert.equal(await convert('大'), '대');
  assert.equal(calls, 1);
});

test('initialization failures can retry without a setup/reset API', async () => {
  let calls = 0;
  const convert = sharedConvert(async () => {
    if (++calls === 1) throw new Error('temporary load failure');
    return new Uint8Array([1,2,3]);
  });
  await assert.rejects(convert('大'), /temporary load failure/);
  await assert.rejects(convert('大'), WebAssembly.CompileError);
  assert.equal(calls, 2);
  let attempts = 0;
  const retry = sharedConvert(async () => { if (++attempts === 1) throw new Error('retry'); return bytes; });
  await assert.rejects(retry('大'));
  assert.equal(await retry('大'), '대');
  assert.equal(attempts, 2);
});

test('complete calls preserve Unicode boundaries and have no pending state', async () => {
  const c = await createEngine(bytes);
  const preserved = '\0\x7f\u0080\u07ff\u0800\ufeff\ufffd\uffff😀\u{10000}\u{10ffff}';
  for (const text of [preserved, '한국어 English 😀', '', preserved.repeat(100)]) {
    assert.equal(c(text), text);
  }
  c('音');
  c('乐');
  assert.equal(c('音乐'), '음악');
  assert.equal(c('學校'), '학교');
});

test('memory growth and malformed input are handled', async () => {
  const c = await createEngine(bytes);
  const mixed = '한국어로 學校와 音乐, 娱乐을 說明합니다. 😀\n';
  assert.equal(c(mixed.repeat(128)), c(mixed).repeat(128));
  assert.equal(c('學校 😀 '.repeat(25000)), '학교 😀 '.repeat(25000));
  assert.equal(c('大'), '대');
  assert.throws(() => c('\ud800'), /surrogate/);
  assert.throws(() => c('a'.repeat((16 * 1024 * 1024) + 1)), /exceeds/);
  assert.throws(() => c('\udc00'), /surrogate/);
  assert.throws(() => c('\ud800A'), /surrogate/);
  await assert.rejects(createEngine(new Uint8Array([1, 2, 3])));
});

test('direct and native encoding agree around the length threshold', async () => {
  const c = await createEngine(bytes);
  for (const units of [1023, 1024, 1025, 4096]) {
    const padding = '한'.repeat(units);
    const text = padding + '\ufeff音樂\0😀娛樂';
    assert.equal(c(text), padding + '\ufeff음악\0😀오락');
    for (const bad of [text + '\ud800', '\udc00' + text, padding + '\ud800x']) {
      assert.throws(() => c(bad), /surrogate/);
    }
  }
  // UTF-16 length fits, but three-byte characters exceed the UTF-8 budget.
  assert.throws(() => c('學'.repeat(Math.floor((16 * 1024 * 1024) / 3) + 1)), /exceeds/);
  assert.equal(c('大'), '대');
});

test('older engines without isWellFormed retain identical results', async () => {
  const descriptor = Object.getOwnPropertyDescriptor(String.prototype, 'isWellFormed');
  let fallback;
  try {
    Object.defineProperty(String.prototype, 'isWellFormed', { value: undefined, configurable: true });
    fallback = await import('../dist/internal.js?without-isWellFormed');
  } finally {
    if (descriptor) Object.defineProperty(String.prototype, 'isWellFormed', descriptor);
    else delete String.prototype.isWellFormed;
  }
  const c = await createEngine(bytes);
  const older = await fallback.createEngine(bytes);
  const corpus = ['音樂 學校 😀\0', '\ufeff한글', 'a'.repeat(1500), '學校 娱乐'.repeat(500)];
  let seed = 123456789;
  const alphabet = Array.from('學校学校音樂音乐娛樂娱乐大韓民國行列後臺后台한글\n a\0😀𠀀カナ');
  for (let i = 0; i < 100; i++) {
    let text = '';
    for (let j = 0; j < 1200; j++) {
      seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
      text += alphabet[seed % alphabet.length];
    }
    corpus.push(text);
  }
  for (const text of corpus) assert.equal(c(text), older(text));
  assert.throws(() => older('a'.repeat(1500) + '\ud800'), /surrogate/);
});

test('raw ABI rejects bad UTF-8 and unprepared lengths', async () => {
  const { instance } = await WebAssembly.instantiate(bytes);
  const w = instance.exports;
  const pointer = w.nmck_prepare(1);
  new Uint8Array(w.memory.buffer)[pointer] = 0xff;
  assert.equal(w.nmck_abi_version(), 2);
  assert.equal(w.nmck_convert(1), -1);
  assert.equal(w.nmck_convert(2), -2);
  assert.equal(w.nmck_prepare(w.nmck_max_input() + 1), 0);
  w.nmck_prepare(0);
  assert.equal(w.nmck_convert(0), 0);
});
