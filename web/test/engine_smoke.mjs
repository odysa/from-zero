// Headless check of the WASM ABI through engine.js (Node 18+, no packages).
// Usage: node web/test/engine_smoke.mjs [native_save_file seed groups firms days]
// With the optional arguments, also checks that the WASM save is byte-identical
// to a native save produced by `bridge/examples/native_save.rs`.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { compileEngine, instantiateEngine, saveEngineString, EngineError } from '../engine.js';

const wasm = readFileSync(fileURLToPath(new URL('../from_zero_bridge.wasm', import.meta.url)));
const module = await compileEngine(wasm);
const e = await instantiateEngine(module);
let checks = 0;
const ok = (c, m) => { assert.ok(c, m); checks++; };
const throwsCode = (fn, code) => {
  try { fn(); } catch (err) { assert.ok(err instanceof EngineError, String(err)); assert.equal(err.code, code); checks++; return; }
  assert.fail(`expected EngineError ${code}`);
};

ok(e.fields.length === 22 && e.fields[1] === 'day', 'stats fields');
throwsCode(() => e.step(1), 1);
throwsCode(() => e.newWorld(42, 0, 1), 2);
throwsCode(() => e.newWorld(42, 100_001, 1), 2);
e.newWorld(42, 50, 6);
ok(e.step(1_000_000) === e.maxStepDays, 'step is capped');
ok(e.stats().day === e.maxStepDays, 'day advanced');
throwsCode(() => e.setFertility(10_001), 2);
e.setFertility(1500);

// Save -> continue vs reload -> continue must match exactly.
const s1 = e.save();
ok(saveEngineString(s1).startsWith('from-zero-sim/'), 'engine string');
e.step(400);
const straight = e.save();
const before = e.stats();
for (const bad of [new Uint8Array(0), new TextEncoder().encode('FZSV'), s1.subarray(0, s1.length - 1)]) {
  assert.throws(() => e.load(bad), EngineError); checks++;
  assert.deepEqual(e.stats(), before, 'failed load must not change the world'); checks++;
}
throwsCode(() => e.load(new Uint8Array(e.x.fz_max_save_bytes() + 1)), 10);
ok(e.x.fz_alloc(0xffffffff) === 0, 'oversized alloc refused');
const flipped = s1.slice(); flipped[50] ^= 1;
throwsCode(() => e.load(flipped), 14);
e.load(s1);
e.step(400);
assert.deepEqual(e.save(), straight); checks++;

// A fresh instance (as after a trap) restores from a save.
const e2 = await instantiateEngine(module);
e2.load(straight);
assert.deepEqual(e2.stats(), e.stats()); checks++;

const [nativeFile, seed, groups, firms, days] = process.argv.slice(2);
if (nativeFile) {
  const e3 = await instantiateEngine(module);
  e3.newWorld(BigInt(seed), Number(groups), Number(firms));
  let left = Number(days);
  while (left > 0) left -= e3.step(left);
  const native = new Uint8Array(readFileSync(nativeFile));
  assert.deepEqual(e3.save(), native, 'WASM save differs from native save'); checks++;
  console.log(`wasm == native save for seed=${seed} groups=${groups} firms=${firms} days=${days} (${native.length} bytes)`);
}
console.log(`engine_smoke: ${checks} checks passed`);
