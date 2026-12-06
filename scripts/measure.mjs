import { readFileSync, writeFileSync } from 'node:fs';
import { brotliCompressSync, constants } from 'node:zlib';

const bytes = readFileSync('dist/no-more-cn-in-ko.wasm');
const brotli = brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } });
writeFileSync('dist/no-more-cn-in-ko.wasm.br', brotli);
const module = await WebAssembly.compile(bytes);
if (WebAssembly.Module.imports(module).length !== 0) throw new Error('Unexpected host imports');
const w = (await WebAssembly.instantiate(module)).exports;
const initial = w.memory.buffer.byteLength;
const input = new TextEncoder().encode('學校 音乐 娱乐');
const ptr = w.nmck_prepare(input.length);
new Uint8Array(w.memory.buffer, ptr, input.length).set(input);
const length = w.nmck_convert(input.length);
if (length < 0) throw new Error('Smoke conversion failed');
const output = new TextDecoder().decode(new Uint8Array(w.memory.buffer, w.nmck_output_ptr(), length));
if (output !== '학교 음악 오락') throw new Error(output);
const sizes = JSON.parse(readFileSync('dist/sizes.json', 'utf8'));
Object.assign(sizes, {
  brotli_bytes: brotli.length,
  wasm_linear_memory_initial: initial,
  wasm_linear_memory_after_smoke: w.memory.buffer.byteLength,
  note: 'Linear memory is not total process RSS. Go/wazero and JS engine overhead are not included.',
});
writeFileSync('dist/sizes.json', JSON.stringify(sizes, null, 2) + '\n');
console.log(JSON.stringify(sizes, null, 2));
