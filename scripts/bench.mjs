import { writeFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import { convert } from '../bindings/ts/dist/node.js';

const report = { method: 'Public async convert, warm initialization; microseconds per awaited call.', node: process.version, platform: `${process.platform}/${process.arch}`, results: [] };
for (const [name, text, iterations] of [
  ['short', '學校 音乐 娱乐', 30000],
  ['mixed', '한국어로 學校와 音乐, 娱乐을 說明합니다. 😀\n'.repeat(128), 1000],
  ['han', '中國漢字大學教育文化科學技術發展'.repeat(128), 1000],
  ['korean', '한글과 English, 숫자 123, 이모지 😀는 그대로 둡니다.\n'.repeat(128), 1000],
]) {
  for (let i = 0; i < 100; i++) await convert(text);
  const samples = [];
  for (let sample = 0; sample < 7; sample++) {
    const start = performance.now();
    for (let i = 0; i < iterations; i++) await convert(text);
    samples.push((performance.now() - start) * 1000 / iterations);
  }
  samples.sort((a, b) => a - b);
  report.results.push({ name, bytes: Buffer.byteLength(text), microseconds_per_call_median: samples[3] });
}
const json = JSON.stringify(report, null, 2) + '\n';
if (process.argv[2]) writeFileSync(process.argv[2], json);
console.log(json);
