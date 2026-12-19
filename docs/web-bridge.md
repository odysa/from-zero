# Browser vertical slice: WASM bridge, Worker and saves

Status: experimental slice on top of `rust-prototype` fc12e97. No backend, no CDN, no
npm or wasm-bindgen, and no new crates. The engine stays authoritative; the page only sends
commands and displays numbers.

## Layout

| Path | Role |
|---|---|
| `src/snapshot.rs` | Versioned binary save/load of `World` (child module; needs `pub mod snapshot;` in `src/lib.rs`). |
| `tests/snapshot_roundtrip.rs` | Save/load/continue determinism and malformed-input tests. |
| `bridge/` | Separate cdylib crate: plain `extern "C"` ABI over the engine. `panic = "abort"`. |
| `bridge/examples/native_save.rs` | Writes a native save to cross-check WASM determinism. |
| `web/engine.js` | Thin JS wrapper over the ABI (used by the Worker and by Node tests). |
| `web/worker.js` | The simulation Worker: bounded chunks, pause, commands, save/load, bench. |
| `web/index.html` | Minimal page: new world, run/pause/step, two commands, export/import. |
| `web/bench.html` | Worker benchmark page (results as JSON). |
| `web/test/*.mjs` | Headless Node checks of the ABI and the Worker protocol. |

## Build and run

```sh
cargo test                                   # engine + snapshot tests
(cd bridge && cargo test)                    # ABI tests (native)
./web/build.sh                               # builds bridge for wasm32, copies web/from_zero_bridge.wasm
node web/test/engine_smoke.mjs               # ABI through engine.js
(cd bridge && cargo run --release --example native_save -- 42 1000 100 3650 /tmp/n.fzsave)
node web/test/engine_smoke.mjs /tmp/n.fzsave 42 1000 100 3650   # WASM save == native save
node web/test/worker_protocol.mjs            # Worker protocol under a Node shim
python3 -m http.server -d web 8000           # then open http://localhost:8000/
```

Module Workers and `fetch` of the `.wasm` need an HTTP origin; `file://` does not work.
The built `web/from_zero_bridge.wasm` is git-ignored; `build.sh` prints its sha256.

## WASM ABI (version 1)

All arguments and returns are 32-bit integers or linear-memory pointers. The module has no imports.

| Export | Meaning |
|---|---|
| `fz_abi_version()` | 1 |
| `fz_new(seed_lo, seed_hi, groups, firms_per_sector)` | Status. Groups 1..=100000, firms 1..=100000 per sector. Replaces the world. |
| `fz_step(days)` | Runs up to `min(days, 3650, MAX_DAY - day)` days; returns days run. Transactional per tick: if a tick would leave the save/reloadable state space, the world is restored to the last valid day (replay from a clone taken at call start; the engine is deterministic) and the error is LIMIT. |
| `fz_max_step_days()` | 3650 |
| `fz_stats_ptr/len`, `fz_stats_fields_ptr/len` | i64 stats vector and its comma-separated field names (append-only). |
| `fz_set_fertility(ppm)` | Status; 0..=10000. |
| `fz_add_housing(units)` | Status; at most 10,000,000 per call, total capped at 10^12. |
| `fz_save()` / `fz_save_ptr()` | Length of the save written to the bridge buffer (0 if no world) / its address. |
| `fz_alloc(len)` / `fz_load(ptr, len)` / `fz_free(ptr, len)` | Copy an untrusted save in, validate and load it. On error the world is unchanged. `fz_alloc` returns null, before allocating, if `len` exceeds the 64 MiB save limit, or if memory runs out. |
| `fz_max_save_bytes()` | 67108864 |
| `fz_error_ptr/len` | UTF-8 message for the latest failure. |

Every state the ABI exposes (after `fz_new`, `fz_step`, `fz_load`, commands) passes the same
validation as a loaded save, so it can always be saved and reloaded.

Status codes: 0 OK, 1 NO_WORLD, 2 BAD_ARG, 3 LIMIT (supported range reached), 10 TOO_LARGE, 11 TRUNCATED, 12 BAD_MAGIC,
13 UNSUPPORTED_VERSION, 14 BAD_CHECKSUM, 15 TRAILING_BYTES, 16 INVALID_STATE.

Scalar arguments are range-checked in the bridge before they reach the engine's `assert!`s.
Save bytes are untrusted and fully validated. Pointer arguments are not validated: the ABI assumes
a trusted host (our Worker) that passes only initialized buffers it got from `fz_alloc` with the
same length. A hostile host could already corrupt WASM memory directly, so this is not a boundary. If an engine
invariant still fails, WASM traps (`panic = "abort"`); the Worker re-instantiates the module,
reloads its last checkpoint (every 365 simulated days and after each command), and reports
`engine_fault` with the recovered day. This recovery path is not exercised by any test,
because no valid input is known to trigger a trap.

## Save format (version 1)

`"FZSV"`, u16 format version, u16 reserved (0), u32 engine-string length, engine string
(`from-zero-sim/<version>`), then every `World` field little-endian (day, RNG state, fertility,
population counters, housing, landlord account, prices, the last `Daily`, POPs, firms, cash
ledger and initial cash, inventories), then a u64 FNV-1a checksum of all preceding bytes.
`write_body` destructures `World`, so adding a field breaks compilation until the save covers it.
Diagnostics are returned by the tick API and are not part of `World`, so they are not saved.
A 1000-group, 300-firm world is 81,483 bytes.

Loading treats the file as untrusted and never calls the assert-based `World::validate`:

1. Size limit (64 MiB), magic, version (checked before the checksum so newer files say
   "unsupported"), then the checksum. The checksum only detects corruption; it is not validation.
2. Bounded parsing: each vector length is checked against a hard limit (100,000 POPs, 300,000
   firms) and against the bytes actually remaining before anything is allocated.
3. Account roles: every POP, firm and landlord account in range and used exactly once; cash and
   inventory vectors have exactly one slot per account.
4. `Result`-based semantic checks with checked arithmetic: non-negative cash summing to the
   recorded initial cash; inventory non-negative and zero for households and the landlord;
   headcounts and `0 <= employed <= adults`; population = initial + births - deaths; employed
   = sum of firm workers; `0 <= workers <= capacity`; positive prices and wages within the
   engine's clamp; fertility 0..=10000; last-day flows non-negative, traded <= supply and demand,
   cash flows <= total cash; occupied housing <= stock. Magnitude bounds keep `tick` arithmetic
   inside i64 with headroom: each good summed over all accounts <= 10^15 (a day adds < 3*10^15);
   day <= 10^9 (the bridge also stops stepping there, so day never overflows and stays a safe JS
   number); initial population and cumulative births/deaths <= 10^15 (one monthly update adds at
   most 10^12). Long native runs can still grow past these bounds through the engine's own
   dynamics; that is an engine-level question, not a save-format one.

Engine version is recorded but not enforced: a save from another engine version loads if it
validates, but replay after loading follows the current rules.

## Worker protocol

`init` is accepted once per Worker; repeated or overlapping `init` is refused with
`already_initialised`, so nothing can replace the engine beneath a run. The engine is only
re-instantiated inside trap recovery. A failed init is not retried; reload the page.

Page → worker: `init{wasmUrl}`, `new{seed,groups,firms}`, `run{days,chunk}`, `pause`,
`step{days}`, `cmd{name,args,reqId}` (`setFertility{ppm}`, `addHousing{units}`), `save{reqId}`,
`load{bytes,reqId}` (ArrayBuffer, transferred), `bench{days,chunk,mode}`.

Worker → page: `ready`, `stats{stats,chunkDays,chunkMs}`, `paused{day,wasRunning,cancelled}`, `done{day}`,
`cmdResult{reqId,day}`, `saved{bytes,engine,day,commands,reqId}`, `loaded{engine,day,reqId}`,
`bench{...}`, `error{code,message,reqId,recoveredDay}`.

The Worker runs one chunk (at most 3650 days) per turn and yields through a `MessageChannel`, so
`pause`, `cmd` and `save` are handled between chunks and always on a day boundary. Pause latency
is bounded by one chunk. Commands are logged with their day and returned with each save (the
log resets on new/load). One long operation (`run` or `bench`) holds a busy lock; each start or
cancel bumps a generation token, and a loop that wakes with a stale token exits without stepping
or posting, so `pause` followed at once by `run` can never leave two loops advancing the world.
While busy, `new`, `load`, `step`, `run` and `bench` are refused with `busy`; `cmd` is refused
during a bench; `pause` cancels either operation (`paused.cancelled`), and a cancelled bench posts
no result.
Saves go to an exported `.fzsave` file and are imported with a file picker; IndexedDB is next.

## What has been checked, and what has not

Unreceipted (2026-12-13 ~22:28-22:34Z on the shared laptop, outside a named slot and without
lockrun; commit 23d36eb, before the boundary fixes; to be re-run with `web/test/validate_all.sh`
in a named slot). Rust 1.95.0, Node v24.16.0:
- `cargo test`: 7 engine tests + 6 snapshot tests pass. The mutation test resealed 3,000
  randomly mutated saves: none panicked in `load`, 269 were accepted (e.g. RNG or day changes),
  and every accepted one passed `World::validate` and ran 3 ticks without panic.
- Bridge ABI test (native) passes. The WASM module has no imports.
- `engine_smoke.mjs`: 18 checks pass, and the WASM save after 3650 days (seed 42, 1000 groups,
  100 firms/sector) is byte-identical to the native save.
- `worker_protocol.mjs`: 15 checks pass under a Node `worker_threads` shim (pause on a chunk
  boundary, busy refusal, command log, failed import leaves the world unchanged,
  reload-and-continue determinism, both bench modes).

Not checked yet:
- No real browser has loaded these pages. Desktop Chrome, desktop Safari, iPhone Safari and
  Android Chrome are all untested; the Node shim is not a browser.
- No benchmark numbers exist. `bench.html` has not been run. When it is: per-chunk results are
  quantiles over chunk means, not tick quantiles; per-tick quantiles are bounded by the timer
  resolution the page reports (coarse unless the page is cross-origin isolated); each result
  reports the Worker's WASM linear-memory size (`wasmMemoryBytes`), while the optional
  `jsHeapUsedBytes` is Chrome's page heap only.
- Trap recovery (`engine_fault`) is untested.
- The boundary fixes from review 7159bf25 (aggregate stock, day limit, counter bounds, `fz_alloc`
  size check), the Worker generation-token/bench-lock fixes from review 9432e15e, and their tests
  were first run in project lead's integrated slot run at e164d12 (all Rust tests passed; the Worker test
  failed on a host-speed-dependent bench-cancel ordering, fixed since). The follow-up fixes from
  review 8c7f9b6e (transactional stepping, init-once) were written without running anything.
- Embedded viewers that block downloads (e.g. sandboxed iframes) will not support export.

## Core policy update: joint shop operating budget
New `World::new` worlds now reserve shop wages and missing input purchases together, crediting held food at the current wholesale quote. Their snapshots use rules code3. Loading historical code0 snapshots preserves wage-only hiring; load never upgrades policy implicitly. Explicit `set_shop_budget(false)` remains for historical comparisons. Experimental codes1 and2 are rejected, not reinterpreted. Native and WASM must be built from the same source for new-world parity.
Evidence: reports/shop-budget/REPORT.md (five paired seeds, final-year food/wage/inactivity gates); this is a simulator-rule improvement, not empirical economic calibration.
