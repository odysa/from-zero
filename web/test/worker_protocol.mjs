// Drives web/worker.js under Node worker_threads with a minimal Web Worker shim
// (self, postMessage/onmessage, fetch of the local .wasm). It checks the message
// protocol, not browser behaviour; real browser checks are listed in docs/web-bridge.md.
// Usage: node web/test/worker_protocol.mjs
import { Worker } from 'node:worker_threads';
import assert from 'node:assert/strict';

const shim = `
  const { parentPort } = require('node:worker_threads');
  const { readFileSync } = require('node:fs');
  globalThis.self = globalThis;
  self.postMessage = (m, transfer) => parentPort.postMessage(m, transfer);
  parentPort.on('message', (data) => self.onmessage({ data }));
  globalThis.fetch = async (url) => {
    const bytes = readFileSync(new URL(url));
    return { ok: true, status: 200, arrayBuffer: async () => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) };
  };
  import(${JSON.stringify(new URL('../worker.js', import.meta.url).href)});
`;
const w = new Worker(shim, { eval: true });
const inbox = [];
let wake = null;
w.on('message', (m) => { inbox.push(m); if (wake) { wake(); wake = null; } });
async function until(type, { allowError = false } = {}) {
  for (;;) {
    const i = inbox.findIndex((m) => m.type === type || m.type === 'error');
    if (i >= 0) {
      const [m] = inbox.splice(i, 1);
      if (m.type === 'error' && !allowError) throw new Error(`worker error: ${m.code} ${m.message}`);
      return m;
    }
    await new Promise((r) => { wake = r; });
  }
}
const send = (m, t) => w.postMessage(m, t || []);
const drain = () => inbox.splice(0);
let checks = 0;
const ok = (c, msg) => { assert.ok(c, msg); checks++; };

// Wait for the module to install onmessage before sending.
await new Promise((r) => setTimeout(r, 200));
send({ type: 'step', days: 1 });
ok((await until('error', { allowError: true })).code === 'not_ready', 'not ready before init');
const wasmUrl = new URL('../from_zero_bridge.wasm', import.meta.url).href;
send({ type: 'init', wasmUrl });
send({ type: 'init', wasmUrl }); // overlapping init, while the first is still fetching
ok((await until('error', { allowError: true })).code === 'already_initialised', 'overlapping init refused');
const ready = await until('ready');
send({ type: 'init', wasmUrl });
ok((await until('error', { allowError: true })).code === 'already_initialised', 'repeat init refused');
ok(ready.fields.length === 22 && ready.maxStepDays === 3650, 'ready');

send({ type: 'step', days: 1 });
ok((await until('error', { allowError: true })).code === 1, 'no world');
send({ type: 'new', seed: 42, groups: 200, firms: 20 });
ok((await until('stats')).stats.day === 0, 'new world at day 0');

// Bounded run, then pause between chunks.
send({ type: 'run', days: 36500, chunk: 30 });
await until('stats');
send({ type: 'pause' });
const paused = await until('paused');
ok(paused.wasRunning && paused.day % 30 === 0 && paused.day < 36500, `paused on a chunk boundary (day ${paused.day})`);
drain();
send({ type: 'run', days: 60, chunk: 30 });
send({ type: 'new', seed: 1, groups: 10, firms: 2 });
ok((await until('error', { allowError: true })).code === 'busy', 'busy while running');
ok((await until('done')).day === paused.day + 60, 'run completes exactly');

// init during a run must not replace the engine beneath it.
drain();
const dayBeforeInitRun = paused.day + 60;
send({ type: 'run', days: 36500, chunk: 30 });
send({ type: 'init', wasmUrl });
send({ type: 'pause' });
ok((await until('error', { allowError: true })).code === 'already_initialised', 'init refused during run');
const pInit = await until('paused');
ok(pInit.cancelled === 'run' && pInit.day > dayBeforeInitRun && pInit.day % 30 === dayBeforeInitRun % 30,
   `run kept advancing the same world (${dayBeforeInitRun} -> ${pInit.day})`);
drain();
send({ type: 'cmd', name: 'setFertility', args: { ppm: 99999 }, reqId: 1 });
ok((await until('error', { allowError: true })).code === 2, 'bad command arg rejected');
send({ type: 'cmd', name: 'addHousing', args: { units: 500 }, reqId: 2 });
const cmd = await until('cmdResult');
ok(cmd.day === pInit.day, 'command logged at day boundary');

send({ type: 'save', reqId: 3 });
const saved = await until('saved');
ok(saved.commands.length === 1 && saved.commands[0].name === 'addHousing' && saved.bytes.byteLength > 1000, 'save carries bytes and command log');
const goodSave = saved.bytes.slice(0);
drain();

// Malformed import: clear error, world unchanged.
send({ type: 'load', bytes: new TextEncoder().encode('not a save').buffer, reqId: 4 });
const bad = await until('error', { allowError: true });
ok(bad.code === 12 && bad.reqId === 4 && /magic/.test(bad.message), `bad import error: ${bad.message}`);
send({ type: 'save', reqId: 5 });
ok(Buffer.compare(Buffer.from((await until('saved')).bytes), Buffer.from(goodSave)) === 0, 'world unchanged after failed import');

// Continue, reload the earlier save, continue again: identical bytes.
send({ type: 'step', days: 365 }); await until('stats');
send({ type: 'save', reqId: 6 }); const a = Buffer.from((await until('saved')).bytes);
send({ type: 'load', bytes: goodSave.slice(0), reqId: 7 }, []); await until('loaded');
send({ type: 'step', days: 365 }); await until('stats');
send({ type: 'save', reqId: 8 }); const b = Buffer.from((await until('saved')).bytes);
ok(Buffer.compare(a, b) === 0, 'reload + continue is deterministic');

for (const mode of ['chunk', 'tick']) {
  send({ type: 'bench', days: 120, chunk: 30, mode });
  const r = await until('bench');
  ok(r.mode === mode && r.samples === (mode === 'tick' ? 120 : 4) && r.p99Ms >= r.p50Ms, `bench ${mode}: ${r.sampleKind}`);
}
// Rapid pause -> run (same turn): the superseded loop must never advance the world.
drain();
send({ type: 'run', days: 36500, chunk: 30 });
await until('stats');
drain();
send({ type: 'pause' });
send({ type: 'run', days: 30, chunk: 7 });
const done2 = await until('done');
await new Promise((r) => setTimeout(r, 300));
const log = drain(); // every message after the first old-run chunk, in order (done2 removed)
const pi = log.findIndex((m) => m.type === 'paused');
ok(pi >= 0 && log[pi].cancelled === 'run', 'pause cancelled the run');
const newChunks = log.slice(pi + 1).filter((m) => m.type === 'stats' && m.chunkDays > 0).map((m) => m.chunkDays);
ok(newChunks.every((c) => c <= 7) && newChunks.reduce((x, y) => x + y, 0) === 30,
   `after pause only the new run stepped: chunks ${newChunks}`);
ok(done2.day === log[pi].day + 30, `exactly 30 days after pause (${log[pi].day} -> ${done2.day})`);
ok(!log.some((m) => m.type === 'done'), 'no second done from the superseded loop');

// While a bench runs, every world-mutating message is refused; pause cancels the bench.
send({ type: 'bench', days: 36500, chunk: 30, mode: 'tick' });
const refused = [
  { type: 'new', seed: 1, groups: 10, firms: 2 },
  { type: 'load', bytes: goodSave.slice(0) },
  { type: 'run', days: 10, chunk: 5 },
  { type: 'bench', days: 10, chunk: 5, mode: 'chunk' },
  { type: 'step', days: 1 },
  { type: 'cmd', name: 'addHousing', args: { units: 1 }, reqId: 9 },
];
// Queue the refused messages and the pause in the same turn as the bench, so they are
// handled at the bench's first yields (every 64 ticks of 36500) regardless of host speed.
for (const m of refused) send(m);
send({ type: 'pause' });
for (const m of refused) ok((await until('error', { allowError: true })).code === 'busy', `${m.type} refused during bench`);
const p3 = await until('paused');
ok(p3.cancelled === 'bench', 'pause cancels bench');
await new Promise((r) => setTimeout(r, 300));
ok(!drain().some((m) => m.type === 'bench'), 'cancelled bench posts no result');
send({ type: 'new', seed: 2, groups: 20, firms: 3 });
ok((await until('stats')).stats.day === 0, 'worker idle again after cancelled bench');

await w.terminate();
console.log(`worker_protocol: ${checks} checks passed`);
