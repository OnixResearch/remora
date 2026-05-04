## Why

Operators now have bounded review, inline-anchor coverage, and review-publication reports, but dashboards must join three artifact files and duplicate aggregation logic. A single bounded dashboard summary artifact reduces downstream parsing and keeps the repo-owned JSON contract explicit.

## What Changes

- Add a fixed `review-dashboard.json` artifact to review orchestration output.
- Summarize review findings/effects/escalation counts, inline-anchor coverage totals, and publication routing counts in one bounded object.
- Preserve existing artifacts and schemas for compatibility.

## Impact

- Files: `src/cli.rs`, `README.md`, `docs/operator-policy.md`, `openspec/specs/code-review/spec.md`.
- APIs: Additive JSON fields/artifact only.
- Testing: focused review-orchestrate artifact test, full cargo verification, OpenSpec validation, `nix flake check`.
