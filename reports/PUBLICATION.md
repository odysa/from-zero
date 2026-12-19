# Publication provenance

This publication snapshot contains the completed core simulator and supporting reports.
Private working copies preserve the original development history and unedited logs.
For publication, internal contributor names and absolute workspace prefixes in comments,
documentation and logs are replaced with role labels and `/workspace/` paths.
Historical commit and review identifiers refer to those private working records and
are not necessarily reachable in this repository. Historical hashes attest to the
original files, not the edited publication copies; they have not been silently recalculated.
CSV data, simulation behavior, test outcomes, and saved-state bytes are unchanged.
The publication operation does not represent a new test or performance measurement.

The final pre-publication verification passed 35 Rust tests, 20 WASM/native checks,
and 32 Worker protocol checks. Browser interaction and browser performance remain
unverified. See `reports/shop-budget/` for the adopted policy and paired results.

## December 19 final snapshot

The current snapshot includes work through private source 6a3a10c. Earlier
verification counts above describe the previous publication, not this tranche.
IND6 preflight at ba261c4 passed 115 tests and 1,800 legacy rows; its first
fixture failure remains preserved. The complete 600-path panel was not run.
Weighted hiring failed its adoption gates; see its full report, including
interrupted attempts. No new tests or simulations were run for this sync.
All Rust source, numeric CSV data and saved-state bytes match the private
snapshot. Nine text files have publication-only path or role redactions;
original hashes and unedited files remain in the private working archive.
The final status added to README/HANDOFF supersedes old next-step directives.
