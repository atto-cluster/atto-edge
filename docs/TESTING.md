# Testing

This repo is qualified by a Rust contract model plus an Atto fixture, per
the mandatory language policy in README.md: Rust and Atto are the only
implementation and testing languages, negative cases are required, skipped
cases never count as passing, and runs record exact revisions and outcomes.

## How to run

```bash
cargo test --all-targets
```

The CI contract workflow (`.github/workflows/contract.yml`) runs the same
command on every push and pull request.

## Rust contract model — `tests/model.rs`

A std-only model of the edge contract: bounded offline buffering, ordered
replay on reconnect, deduplication and explicit degradation. Each rule
carries a positive and a negative case:

- `offline_buffer_is_bounded` — the buffer never exceeds its budget.
- `reconnect_replays_in_order` — buffered work drains oldest-first.
- `reconnect_deduplicates_redelivered_work` — duplicates are not applied
  twice.
- `degradation_is_explicit` — a partial failure records a degraded mode.

Seeded tests use a deterministic LCG so a failure is replayable from the
same seed.

## Atto fixture — `atto/edge.atto`

The same rules expressed in Atto. Marked NOT_EXECUTED: the Atto backend
for this repo is not yet verified, so the fixture is a written contract,
not a passing test, until a backend runs it. Outcomes will be recorded
here with the exact revision.

## Qualification areas

README.md names: offline buffering, reconnect, deduplication and
degradation. All four are covered by the cases above.