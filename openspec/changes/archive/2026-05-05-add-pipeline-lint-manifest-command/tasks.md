## Phase 1: Specification

- [x] Define pipeline manifest lint scope, non-goals, and read-only boundary.
- [x] Add delta requirements for manifest-driven lint ordering, aggregate diagnostics, and no ambient path inference.

## Phase 2: Implementation

- [x] Add bounded manifest DTOs and `pipeline lint --manifest <path> [--output <report.json>]` CLI handling.
- [x] Reuse existing per-kind config lint validation and aggregate per-stage reports.
- [x] Add positive and negative tests for manifest lint, unsupported schema/order mismatch/path mismatch, and structured diagnostics.

## Phase 3: Dogfood and Docs

- [x] Update the Nickel dogfood script to call `pipeline lint` for aggregate validation.
- [x] Document the operator workflow in README/config/operator docs.

## Phase 4: Verification and Closeout

- [x] Run focused live pipeline-lint smoke and Rust tests.
- [x] Run workspace checks, OpenSpec validation, diff checks, nextest, and flake check as appropriate.
- [x] Archive the change, inspect canonical spec diffs/EOF, update reusable skill references, commit, and push.
