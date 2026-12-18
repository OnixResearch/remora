## Phase 1: Failed-attempt evidence model

- [x] [serial] Add/confirm bounded reasoning attempt statuses and failure codes for timeout, nonzero exit, and response-validation failure paths tied to `r[hermes-orchestration.validated-effects.timeout-attempt-evidence]`.
- [x] [serial] Ensure the reasoning shell records an attempt before process execution can timeout and preserves role/profile/CLI/provider/model metadata for primary and fallback attempts.

## Phase 2: Artifact projection

- [x] [depends:failed-attempt-evidence] Write `review-hermes-report.json` for failed execute attempts after request extraction and reference it from `review-schedule-item.json` and root `review-schedule-report.json`.
- [x] [depends:failed-attempt-evidence] Project failed primary/fallback attempt counts into rollup, status, and dashboard artifacts while preserving accepted fallback count semantics.

## Phase 3: Verification

- [x] [parallel] Add token-free fake reasoner tests/smokes for timeout and nonzero fallback attempts.
- [x] [parallel] Add regression assertions that failed reasoning runs do not publish comments or mutate repository state.
- [x] [serial] Run focused Rust tests, `openspec validate preserve-reasoning-timeout-attempt-evidence --strict --json`, `openspec validate --specs --json`, and `git diff --check`.
