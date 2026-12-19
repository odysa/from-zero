# Integrated browser slice validation — 2026-12-13

Source 190b9ef, named scheduler slot 9724e2e0 through22:53 UTC, lockrun label `project lead from-zero integrated browser correctness`, nice10, jobs4. Runner exited0 and loopback server stopped at22:48Z; release21f9b6ba.

9 engine,9 snapshot,6 bridge tests passed;20 WASM smoke checks passed, including native/WASM byte-identical81,483-byte day3650 save;32 Worker protocol checks passed. Raw output retained here. First integrated run's failed cancellation harness is retained in ../integrated-validation-1. It waited for busy replies before sending pause and could miss an already-completed benchmark; fixed by ordering cancellation in the same sender turn, preserving the assertion.

Raft preview PdBqrQFUCmGJJ3nUfQgdzX v2 loaded real Worker/WASM and default world in a headless browser, no console/resource errors, mobile390px and desktop1280px screenshots inspected. Initial mobile buttons wrapped vertically; v2 corrects this and viewport scrolling.

No interactive local Safari/Chrome session was available. An additional hosted browser harness (artifact9aS6usvWj2nj2tiQRf2YJR v2) stopped on sandbox CSP refusing fetch(blob:) during export inspection. This is not a save/import pass. The harness and failed hosted report remain preserved. OS file dialogs and full browser download/import acceptance remain unverified. User directed core-first at e12e5f6c; browser work frozen, task2backlog. No timing or browser-performance claims.
