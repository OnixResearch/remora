## Phase 1: Spec

- [x] Define config-driven reasoning CLI selection and override precedence.

## Phase 2: Implementation

- [x] Add Rust operator config fields for reasoning CLI defaults.
- [x] Add Nickel schema/default policy fields for reasoning CLI defaults.
- [x] Wire orchestration, review, schedule, and saved-request execution to use config defaults.
- [x] Preserve command-line override precedence without mutating exported config.
- [x] Add tests for config defaults, override precedence, and invalid profile rejection.

## Phase 3: Verification

- [x] Run targeted Rust tests and Nickel export validation.
- [x] Run full workspace checks.
- [x] Archive the OpenSpec change and commit.
