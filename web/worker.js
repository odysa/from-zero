// Simulation Worker. Owns the only engine instance; the page never touches it.
//
// Page -> worker: init{wasmUrl} | new{seed,groups,firms} | run{days,chunk} | pause
//                 | step{days} | cmd{name,args,reqId} | save{reqId} | load{bytes,reqId}
//                 | bench{days,chunk,mode:'chunk'|'tick'}
// Worker -> page: ready{abi,fields,maxStepDays} | stats{stats,chunkDays,chunkMs}
//                 | paused{day,wasRunning,cancelled} | done{day} | saved{bytes,engine,day,commands,reqId}
//                 | loaded{engine,day,reqId} | cmdResult{reqId} | bench{...}
//                 | error{code,message,reqId?,recoveredDay?}
//
// Work runs in bounded chunks. Messages (pause, cmd, save) are only handled
// between chunks, so pause latency is bounded by one chunk and commands always
// apply on a day boundary. Commands are logged with their day for replay.

import { compileEngine, instantiateEngine, saveEngineString, EngineError } from './engine.js';

const CHECKPOINT_DAYS = 365;
let module = null;
let engine = null;
// Exactly one long operation at a time. `gen` is bumped whenever an operation
// starts or is cancelled; a loop that wakes up holding an older token exits
// without touching the world or posting anything.
let busy = null; // null | 'run' | 'bench'
// init is accepted exactly once. The engine is only ever replaced inside
// recoverFromTrap; a failed init is not retried (reload the page).
let initStarted = false;
let gen = 0;
let chunk = 30;
let commands = [];
let checkpoint = null; // last good save, used to recover from an engine trap

const post = (msg, transfer) => self.postMessage(msg, transfer || []);

// Yield to the event loop without setTimeout's nested-timer clamping.
const channel = new MessageChannel();
const yieldQueue = [];
channel.port1.onmessage = () => yieldQueue.shift()();
const yieldNow = () => new Promise((r) => { yieldQueue.push(r); channel.port2.postMessage(0); });

function errorMsg(e, reqId) {
  if (e instanceof EngineError) return { type: 'error', code: e.code, message: e.message, reqId };
  return { type: 'error', code: 'host_error', message: String(e && e.message || e), reqId };
}

// A WebAssembly trap means an engine invariant failed; the instance is unusable.
async function recoverFromTrap(e, reqId) {
  gen++; busy = null;
  engine = await instantiateEngine(module);
  let recoveredDay = null;
  if (checkpoint) { engine.load(checkpoint); recoveredDay = engine.stats().day; }
  post({ type: 'error', code: 'engine_fault', message: String(e.message || e), reqId, recoveredDay });
  if (recoveredDay !== null) post({ type: 'stats', stats: engine.stats(), chunkDays: 0, chunkMs: 0 });
}

async function guarded(fn, reqId) {
  try { return await fn(); }
  catch (e) {
    if (e instanceof WebAssembly.RuntimeError) await recoverFromTrap(e, reqId);
    else post(errorMsg(e, reqId));
  }
}

function maybeCheckpoint() {
  const day = engine.stats().day;
  if (!checkpoint || day % CHECKPOINT_DAYS < chunk) checkpoint = engine.save();
}

function stepChunk(days) {
  const t0 = performance.now();
  const n = engine.step(days);
  const ms = performance.now() - t0;
  maybeCheckpoint();
  post({ type: 'stats', stats: engine.stats(), chunkDays: n, chunkMs: ms });
  return n;
}

async function runLoop(token, days) {
  let remaining = days;
  try {
    while (token === gen && remaining > 0) {
      remaining -= stepChunk(Math.min(chunk, remaining));
      await yieldNow(); // pause/cmd/save messages are handled here
    }
  } catch (e) {
    if (token === gen) { busy = null; gen++; }
    throw e;
  }
  if (token === gen) { busy = null; post({ type: 'done', day: engine.stats().day }); }
}

function requireWorld() {
  if (!engine || !engine.hasWorld()) throw new EngineError(1, 'no world: create or load one first');
}

function requireIdle() {
  if (busy) throw new EngineError('busy', `a ${busy} is in progress; pause it first`);
}

const clampDays = (d, lo) => Math.max(lo, Math.min(Number.isFinite(+d) ? Math.floor(+d) : lo, 1e9));
const clampChunk = (c) => Math.max(1, Math.min(Math.floor(+c) || 30, engine.maxStepDays));

function quantile(sorted, q) {
  if (!sorted.length) return null;
  return sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))];
}

// Holds the busy lock for its whole duration; `pause` cancels it (no bench result is posted).
async function bench({ days, chunk: c, mode }) {
  requireWorld(); requireIdle();
  if (mode !== 'tick' && mode !== 'chunk') throw new EngineError(2, `unknown bench mode ${mode}`);
  c = clampChunk(c);
  const token = ++gen;
  busy = 'bench';
  const samples = [];
  let left = clampDays(days, 1);
  const t0 = performance.now();
  try {
    while (left > 0) {
      const want = mode === 'tick' ? 1 : Math.min(c, left);
      const s = performance.now();
      const n = engine.step(want);
      const e = performance.now() - s;
      samples.push(mode === 'tick' ? e : e / n);
      left -= n;
      if (samples.length % 64 === 0) {
        await yieldNow();
        if (token !== gen) return; // cancelled by pause (or superseded); post nothing
      }
    }
  } finally {
    if (token === gen) { busy = null; gen++; }
  }
  const total = performance.now() - t0;
  const sorted = samples.slice().sort((a, b) => a - b);
  const mean = samples.reduce((a, b) => a + b, 0) / samples.length;
  post({
    type: 'bench', mode, days, chunk: mode === 'tick' ? 1 : c,
    // In 'chunk' mode each sample is one chunk's mean ms per tick; quantiles are over chunk means.
    // In 'tick' mode each sample is one individually timed tick.
    sampleKind: mode === 'tick' ? 'individually timed ticks' : 'per-chunk mean ms/tick',
    samples: samples.length, meanMs: mean,
    p50Ms: quantile(sorted, 0.5), p95Ms: quantile(sorted, 0.95), p99Ms: quantile(sorted, 0.99),
    maxMs: sorted[sorted.length - 1], wallMs: total,
    wasmMemoryBytes: engine.x.memory.buffer.byteLength,
    timerResolutionMs: timerResolution(), crossOriginIsolated: self.crossOriginIsolated === true,
    stats: engine.stats(),
  });
}

function timerResolution() {
  let min = Infinity;
  for (let i = 0; i < 50; i++) {
    const a = performance.now(); let b = a;
    while (b === a) b = performance.now();
    min = Math.min(min, b - a);
  }
  return min;
}

const handlers = {
  async init({ wasmUrl }) {
    if (initStarted) throw new EngineError('already_initialised', 'init accepted only once per Worker');
    initStarted = true;
    const resp = await fetch(wasmUrl);
    if (!resp.ok) throw new EngineError('fetch_failed', `${wasmUrl}: HTTP ${resp.status}`);
    module = await compileEngine(await resp.arrayBuffer());
    engine = await instantiateEngine(module);
    post({ type: 'ready', abi: 1, fields: engine.fields, maxStepDays: engine.maxStepDays });
  },
  new({ seed, groups, firms }) {
    requireIdle();
    engine.newWorld(seed, groups, firms);
    commands = []; checkpoint = engine.save();
    post({ type: 'stats', stats: engine.stats(), chunkDays: 0, chunkMs: 0 });
  },
  run({ days, chunk: c }) {
    requireWorld(); requireIdle();
    chunk = clampChunk(c);
    const token = ++gen;
    busy = 'run';
    runLoop(token, clampDays(days, 0)).catch((e) => guarded(() => { throw e; }));
  },
  pause() {
    const was = busy;
    if (busy) { gen++; busy = null; } // any sleeping loop now holds a stale token
    // Reached only between chunks, so the world is already on a day boundary.
    post({ type: 'paused', day: engine && engine.hasWorld() ? engine.stats().day : null,
           wasRunning: was === 'run', cancelled: was });
  },
  step({ days }) {
    requireWorld(); requireIdle();
    stepChunk(clampChunk(days));
  },
  cmd({ name, args, reqId }) {
    requireWorld();
    if (busy === 'bench') throw new EngineError('busy', 'a bench is in progress; pause it first');
    const day = engine.stats().day;
    if (name === 'setFertility') engine.setFertility(args.ppm);
    else if (name === 'addHousing') engine.addHousing(args.units);
    else throw new EngineError('unknown_command', `unknown command ${name}`);
    commands.push({ day, name, args });
    checkpoint = engine.save();
    post({ type: 'cmdResult', reqId, day });
    post({ type: 'stats', stats: engine.stats(), chunkDays: 0, chunkMs: 0 });
  },
  save({ reqId }) {
    requireWorld();
    const bytes = engine.save();
    post({ type: 'saved', reqId, bytes: bytes.buffer, engine: saveEngineString(bytes),
           day: engine.stats().day, commands: commands.slice() }, [bytes.buffer]);
  },
  load({ bytes, reqId }) {
    requireIdle();
    engine.load(new Uint8Array(bytes)); // throws, world unchanged, on any error
    commands = []; checkpoint = engine.save();
    post({ type: 'loaded', reqId, engine: saveEngineString(bytes), day: engine.stats().day });
    post({ type: 'stats', stats: engine.stats(), chunkDays: 0, chunkMs: 0 });
  },
  bench(msg) { return bench(msg); },
};

self.onmessage = (ev) => {
  const msg = ev.data || {};
  const h = handlers[msg.type];
  if (!h) { post({ type: 'error', code: 'unknown_message', message: String(msg.type) }); return; }
  if (msg.type !== 'init' && !engine) { post({ type: 'error', code: 'not_ready', message: 'engine not initialised', reqId: msg.reqId }); return; }
  guarded(() => h(msg), msg.reqId);
};
