## Why

Changebot already produces scheduler-friendly reports, review dashboards, and validated reasoning artifacts, but operator-driven autonomous stints still require too much transcript interpretation and manual bookkeeping. The brainstormed improvements point to one cohesive operability seam: make a Changebot run resumable, verifiable, budget-aware, and safe to delegate without scraping human chat or trusting unverified subagent claims.

## What Changes

- Add an operator-stint workflow that records chosen objective, repo context snapshot, stage budget, verification gates, side-effect receipts, and turn-end status as bounded artifacts.
- Extend schedule/review/orchestration status outputs with reusable resume packets and OpenSpec-aware active-queue summaries.
- Add verified-commit and post-run review receipts so operators can tell what was changed, verified, committed, pushed, or intentionally left dirty.
- Add optional skill/policy maintenance suggestions as report-only artifacts, not automatic global memory mutation.
- Strengthen delegated work receipts so parent orchestration verifies files, diffs, tests, commits, and pushed refs before reporting success.

## Capabilities

### New Capabilities
- `operator-stint`: Bounded autonomous stint lifecycle and resume artifacts.
- `operator-receipts`: Structured receipts for verification, commits, side effects, and delegated work.

### Modified Capabilities
- `hermes-orchestration`: Adds budget-aware orchestration, resume packets, policy suggestions, and status UX.
- `architecture`: Keeps the new behavior in the shell/reports while preserving deterministic core boundaries.
- `code-review`: Reuses dashboard/status patterns for post-run review hooks.

## Impact

- **Files**: New shell-side commands/artifacts, core DTOs/planners for bounded status models, docs/operator policy, tests, and OpenSpec specs.
- **APIs**: Adds JSON artifacts such as `operator-stint.json`, `repo-resume.json`, `verification-receipts.json`, `delegation-receipts.json`, and `post-run-review.json`.
- **Dependencies**: No new model/provider dependency; optional reasoning remains behind existing neutral reasoning seams.
- **Testing**: Validate OpenSpec, add core invalid-path tests for bounds/receipt states, std/CLI fixture tests for artifact writing, and focused scheduler/status smoke tests.
