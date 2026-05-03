## Phase 1: Specification

- [x] Add OpenSpec proposal/design/tasks/spec delta for persisted orchestration reports.

## Phase 2: Implementation

- [x] Add `changebot orchestrate` command with bounded explicit arguments and fixed report artifact paths.
- [x] Reuse existing plan/apply/publish validation paths so guarded execution and Forgejo/Gitea pushed-ref readiness remain authoritative.
- [x] Update operator docs and help text for Hermes cron usage.

## Phase 3: Verification

- [x] Add CLI tests for successful dry-run artifact persistence and invalid publish/mode combinations.
- [x] Run focused/full verification, archive the OpenSpec change, and commit the slice.
