## Why

`pipeline run --resume` currently treats the presence of a deterministic stage report file as completed-stage evidence. That prevents accidental re-execution, but a stale, malformed, or mismatched report can hide that a stage should be rerun.

## What Changes

- Validate existing resume report artifacts before skipping stages.
- Treat malformed, wrong-command, wrong-state-dir, or stale report files as incomplete rather than completed.
- Preserve explicit resume semantics, stage-lint-first behavior, and bounded run receipts.

## Impact

- **CLI**: `changebot pipeline run --resume` skip decisions become validation-backed.
- **Tests**: Add resume negative coverage for stale/corrupt report artifacts.
- **Docs**: Clarify that resume skips only validated fresh stage reports.
