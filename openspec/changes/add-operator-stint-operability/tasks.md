## Phase 1: Spec Foundation

- [x] Create proposal, design, tasks, and delta specs for operator stint operability.
- [x] Run strict OpenSpec validation and commit the spec-only package.

## Phase 2: Core Models

- [x] Add bounded core DTOs for operator stints, repo resume packets, budget state, side-effect receipts, delegation receipts, verified-commit receipts, and post-run review summaries.
- [x] Add invalid-path tests for oversized receipts, missing verification evidence, unsupported side-effect kinds, and delegated success without parent verification.

## Phase 3: Shell Artifact Writers

- [ ] Add std/CLI writers for `operator-stint.json`, `repo-resume.json`, `verification-receipts.json`, `delegation-receipts.json`, and `post-run-review.json` under explicit state directories.
- [ ] Add fixture tests proving token-free dry-runs write bounded artifacts and redact ambient paths/secrets.

## Phase 4: Status and Dashboard UX

- [ ] Extend schedule/review/orchestration status summaries with active OpenSpec queue, dirty state, verification status, commit/push status, and exactly one next-step recommendation.
- [ ] Add fail-on selectors for missing receipts, unverified delegated work, dirty-after-mutation, and budget-exceeded mutation attempts.

## Phase 5: Verification and Documentation

- [ ] Document the operator stint lifecycle and resume packet format in repo-local operator docs.
- [ ] Run focused core/std/CLI tests, workspace checks, OpenSpec validation, and whitespace checks.
