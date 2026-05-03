## Phase 1: Orchestration artifacts

- [x] Add OpenSpec delta for fixed Hermes request/report orchestration artifacts.
- [x] Extract `AskHermes` effects from generated plans into bounded request artifacts.

## Phase 2: Execution wiring

- [x] Add `--hermes-dry-run` / `--hermes-execute` orchestration modes.
- [x] Reuse the bounded Hermes CLI client and persist per-request reports.
- [x] Add CLI tests for dry-run validation and mode rejection.

## Phase 3: Verification

- [x] Run focused and full verification.
- [x] Archive the OpenSpec change.
