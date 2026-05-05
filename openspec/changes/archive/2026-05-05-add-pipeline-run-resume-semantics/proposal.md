## Why

`changebot pipeline run` now gives operators one-command manifest execution receipts, but rerunning after a partial or successful run re-executes every completed stage. That makes retries noisy and can overwrite useful artifacts even when upstream stage receipts are already present.

## What Changes

- Add explicit resume/skip semantics to `changebot pipeline run`.
- Require completed-stage detection to be based on expected stage report artifacts under the manifest `state_dir`; no ambient path inference.
- Keep lint-before-stage behavior for both executed and skipped stages.
- Record skipped stages in the bounded pipeline run receipt.

## Capabilities

### Modified Capabilities
- `pipeline-run-manifest`: Adds operator-requested resume behavior for already completed stages.

## Impact

- **Files**: CLI pipeline runner, tests, docs, dogfood script, OpenSpec.
- **APIs**: Adds `changebot pipeline run --resume --manifest <manifest> [--output <report>]`; extends run receipts with skipped stage status.
- **Testing**: Focused pipeline run tests, Nickel dogfood script, OpenSpec validation, workspace checks.
