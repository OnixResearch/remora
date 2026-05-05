## Why

Live dogfooding `changebot operator-stint` produced valid operator artifacts, but `review-schedule status --operator-state-dir ...` failed when no review-schedule state existed. Operators need a scheduler-friendly way to inspect fresh operator-stint receipts before any schedule rollup has been created.

## What Changes

- Add an operator-only fallback for `review-schedule status` when schedule summary and pre-run failure artifacts are absent.
- Preserve fail-on selector behavior for operator receipt health selectors.
- Keep the fallback read-only apart from writing the normal last-status artifact under the requested schedule state directory.

## Impact

- **Files**: `src/cli.rs`, OpenSpec hermes-orchestration spec.
- **APIs**: `review-schedule status` can return healthy/degraded operator-only status without prior schedule runs.
- **Testing**: focused CLI tests, live operator-stint/status smoke, Rust/Nix gates.
