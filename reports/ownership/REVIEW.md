# Static self-review before execution

This is author review, not independent review. Only lib.rs module export and new isolated ownership files are changed; World tick and snapshot implementations are unchanged.

- Commands have no payer field; trusted host supplies controller identity resolved from a fixed map. Scenario operations and snapshot loading remain trusted host facilities, not player commands.
- Clone/validate/commit ensures a rejection after any intermediate write leaves original state and sequence unchanged, including overflow at a later distribution recipient.
- Reserved shares are counted across all outstanding offers; cancellation and clock expiry release them. Offer identifiers are globally accepted sequence numbers and cannot be reused.
- Cash recipient addition and share additions are checked; distributions multiply nonnegative i64 cash by u64 units in u128 (product fits), and allocate a bounded remainder with deterministic ties.
- Snapshot counts are bounded by remaining byte lengths before iteration; duplicate keys, trailing bytes, unknown version, invalid identities, amounts, holdings, reservations and noncanonical ordering are rejected.
- Receipts are returned, not accumulated. Snapshot explicitly stores controllers, clock, sequence and outstanding reservations; independent OWN1 format does not reuse World codes.

Known limitations: copying the whole module per command prioritizes atomicity over scale. No integration, individual player modeling, financial accounting, independent review or performance claim.
