## Phase 1: Specification

- [x] Create proposal, design, tasks, and hermes-orchestration delta spec for pipeline receipt summaries.
- [x] Validate OpenSpec change strictly.

## Phase 2: Implementation

- [x] Add `pipeline summarize --input <pipeline-run-report.json> [--format json|text] [--output <summary>]` parsing and bounded summary DTO/text rendering.
- [x] Preserve read-only behavior and return nonzero for non-ok summarized run reports after writing/printing the summary.
- [x] Add success, skipped/resume, and failed-run summary tests.

## Phase 3: Docs and Dogfood

- [x] Update README/operator/config docs and Nickel dogfood script to demonstrate summary output.
- [x] Run focused and expanded verification.

## Phase 4: Closeout

- [x] Archive the completed OpenSpec change, validate all specs, update reusable skill reference, commit, push, and verify a clean worktree.
