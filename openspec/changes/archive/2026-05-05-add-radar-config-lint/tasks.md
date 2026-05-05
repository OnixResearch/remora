## Phase 1: Spec foundation

- [x] Create proposal/design/tasks and delta spec for radar config lint.

## Phase 2: Implementation

- [x] Add `changebot config lint --kind <kind> --input <config.json>` with read-only validation for extraction-radar, tigerstyle-radar, external-analysis, and radar-correlate configs.
- [x] Add focused tests for valid generated configs and stale/invalid Tiger Style policy config failure.
- [x] Update operator docs/help for the lint command.

## Phase 3: Verification and archive

- [x] Run focused tests, package checks/clippy, OpenSpec validation, and live smoke over demo-generated configs.
- [x] Archive the completed OpenSpec change and push the verified commit.
