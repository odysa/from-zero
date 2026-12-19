# Daily personal labor choices delivered

Measured source: c5be50849725f85eddc249e515fbd362ac7dd028, based on the 8016eab contract and deee0dd bounded individual scenario. Opt-in native API/example only. No default World policy change, public push or main merge.

## What works

`individual::labor_choice::ChoiceScenario` accepts one intention with each daily advance: AnyJob, Sector(Farm|Mill|Shop), or Rest. Selection applies only to that day. The receipt reports the intention and Rested, Employed or NotMatched alongside the existing wage, food, rent, pooled transfer and cash fields. NotMatched means no personal hire under that day's matching process; it does not mean the market has no vacancies.

A restricted applicant stays eligible for later firms in the chosen sector. The choice-enabled hiring path scans the existing rotated participant order for each firm, passing over ineligible or already-employed participants. It does not give the person priority or let them block NPCs. A person can be paid for at most one worker-day. Rest changes the labor offer alone: population, consumption, independent housing and the legacy pooled-transfer adult weight remain present.

The IND2 envelope stores the full combined state and last intention/outcome. It nests canonical IND1 state internally with one authoritative World ledger, while the public loaders reject cross-format input. There is no public migration or mutable access to the inner scenario. Choice/outcome/employer links, length, canonical encoding, checksum, sequence and horizon are validated. Host controller IDs and checksums are not network authentication or tamper-proof storage.

Original IND1 APIs and command behavior remain available. Ordinary World still uses the original shared hiring cursor. The new mode retains the29day horizon, automatic food/housing, $50 conserved opening extraction and pooled transfers distinct from share dividends. Lifecycle and company ownership integration are not implemented.

## Validation

The first run completed successfully:61core tests (including8new labor-choice tests),9snapshot tests and6bridge tests, total76. No failed run occurred in this tranche.

- AnyJob matched every original personal receipt field and the complete embedded World and IND1 bytes across29days at each of4source positions (116day comparisons).
- Controlled fixtures verified Farm rejection followed by Shop hire, continued NPC hiring past an ineligible player, exact300cent wage transfers, single employment, rest with unchanged needs/pool weight, and mismatch/unfunded/exhausted cases without invented causal unemployment labels.
- Mixed daily choices restored and advanced byte-identically, with atomic wrong-controller, sequence, duplicate and horizon rejections. Unknown/contradictory format tags, truncation, checksum damage, trailing bytes and cross-format loads were rejected.
- Existing archived ordinary rule0/rule3 byte fixtures passed. Existing IND1 tests, including29day replay, passed unchanged.
- Native example ran five seeds with1000groups/100firms per sector and29days each, giving145restore/advance byte comparisons with conserved cash, population and adults. CSV rows independently re-summed by the author's packaging script reconcile each personal cash equation. This is author validation, not independent external review.

Raw commands, toolchain and process timestamps are in evidence/run-1/RECEIPT.json and stdout/stderr files. Original raw directory: deliverables/labor-choice-raw-1. Packaged text replaces only the agent workspace prefix with `<workspace>`; CSV and IND2 bytes are unchanged. HASHES.json records packaged and original file hashes. SUMMARY.json is derived from the CSV.

## Example and limits

The example repeats AnyJob, Rest, Farm, Mill, Shop, starting with AnyJob on day1. In each seed it records6rest days,1employed day and22seeking-but-unmatched days; wages300c, pooled transfers4826c,29food days,28housed days and1142c closing cash. These outcomes are descriptive, not an optimized work strategy or welfare comparison. All five seeds share this pre-monthly trajectory, so they are not five independent economic outcomes.

Labor matching still uses aggregate firm plans and group rotation. The new scan is unoptimized and carries no performance/scaling claim. A job board, persistent contracts, wage negotiation, manual shopping, monthly personal lifecycle and shareholder income remain outside this delivery. Ordinary rule economics are unchanged; the optional restricted choices can change the scenario trajectory without compensation for foregone wages.

## Execution receipt

scheduler294a8651 authorized12:10–12:17UTC, following release0d783c4c; notice d3873b33. Tests/example ran12:10:15–12:10:41UTC under lockrun, nice10, jobs4 and a240second total subprocess deadline. Packaging/reconciliation also ran under lockrun with a30second alarm before release59ebece1. Lock absent and no remaining test/runner/example processes at release. No installations, browser work, performance measurements or public publication.
