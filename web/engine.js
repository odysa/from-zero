// Thin, dependency-free wrapper over the from-zero-bridge WASM ABI.
// Used by worker.js in the browser and by test/engine_smoke.mjs under Node.
// The engine stays authoritative: this file only moves bytes and numbers.

export const EXPECTED_ABI = 1;

export class EngineError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code; // number from the bridge, or a string for host-side errors
  }
}

const decoder = new TextDecoder();

export async function compileEngine(source) {
  // source: ArrayBuffer/Uint8Array of the .wasm file
  return WebAssembly.compile(source);
}

export async function instantiateEngine(module) {
  const instance = await WebAssembly.instantiate(module, {});
  return new Engine(instance);
}

export class Engine {
  constructor(instance) {
    this.x = instance.exports;
    const abi = this.x.fz_abi_version();
    if (abi !== EXPECTED_ABI) throw new EngineError('abi_mismatch', `bridge ABI ${abi}, page expects ${EXPECTED_ABI}`);
    this.maxStepDays = this.x.fz_max_step_days();
    this.fields = this.string(this.x.fz_stats_fields_ptr(), this.x.fz_stats_fields_len()).split(',');
  }
  // Views must be recreated after any call that may grow memory.
  bytes(ptr, len) { return new Uint8Array(this.x.memory.buffer, ptr, len); }
  string(ptr, len) { return decoder.decode(this.bytes(ptr, len)); }
  lastError() { return this.string(this.x.fz_error_ptr(), this.x.fz_error_len()); }
  check(code) { if (code !== 0) throw new EngineError(code, this.lastError()); }

  newWorld(seed, groups, firmsPerSector) {
    const s = BigInt.asUintN(64, BigInt(seed));
    const lo = Number(s & 0xffffffffn) >>> 0;
    const hi = Number(s >> 32n) >>> 0;
    this.check(this.x.fz_new(lo, hi, groups >>> 0, firmsPerSector >>> 0));
  }
  hasWorld() { return this.x.fz_has_world() === 1; }

  // Runs at most maxStepDays per call; returns days actually run.
  step(days) {
    const n = this.x.fz_step(Math.max(0, Math.min(days, this.maxStepDays)) >>> 0);
    if (n === 0 && days > 0) throw new EngineError(this.hasWorld() ? 'step_refused' : 1, this.lastError());
    return n;
  }

  stats() {
    const len = this.x.fz_stats_len();
    const v = new BigInt64Array(this.x.memory.buffer, this.x.fz_stats_ptr(), len);
    const out = {};
    // Values fit comfortably in a double for this prototype's magnitudes.
    for (let i = 0; i < len; i++) out[this.fields[i]] = Number(v[i]);
    return out;
  }

  save() {
    const len = this.x.fz_save();
    if (len === 0) throw new EngineError(1, this.lastError());
    return this.bytes(this.x.fz_save_ptr(), len).slice(); // copy out of WASM memory
  }

  // On failure throws and leaves the current world unchanged.
  load(bytes) {
    if (!(bytes instanceof Uint8Array)) bytes = new Uint8Array(bytes);
    if (bytes.byteLength > this.x.fz_max_save_bytes()) {
      throw new EngineError(10, `save is ${bytes.byteLength} bytes; limit is ${this.x.fz_max_save_bytes()}`);
    }
    const len = bytes.byteLength >>> 0;
    const ptr = this.x.fz_alloc(len);
    if (ptr === 0) throw new EngineError(10, this.lastError() || 'could not allocate save buffer');
    try {
      this.bytes(ptr, len).set(bytes);
      this.check(this.x.fz_load(ptr, len));
    } finally {
      this.x.fz_free(ptr, len);
    }
  }

  setFertility(ppm) { this.check(this.x.fz_set_fertility(ppm >>> 0)); }
  addHousing(units) { this.check(this.x.fz_add_housing(units >>> 0)); }
}

// Engine version string recorded in a save header (no validation).
export function saveEngineString(bytes) {
  const b = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  if (b.length < 12 || decoder.decode(b.subarray(0, 4)) !== 'FZSV') return null;
  const dv = new DataView(b.buffer, b.byteOffset, b.byteLength);
  const n = dv.getUint32(8, true);
  if (n > 256 || 12 + n > b.length) return null;
  return decoder.decode(b.subarray(12, 12 + n));
}
