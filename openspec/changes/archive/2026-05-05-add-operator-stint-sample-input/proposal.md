## Why

Fresh operator-stint dogfood works, but the first step is still hand-authoring a large, exact `OperatorStint` JSON payload. That is error-prone because the schema uses precise bounded DTO names and externally-tagged receipt evidence variants.

## What Changes

- Add a first-class `operator-stint sample` command that emits a valid bounded template input.
- Allow operators to override common fields such as repository identity, branch/ref, objective, and output path without ambient token or remote discovery.
- Keep the existing `operator-stint --input ...` execution path unchanged.

## Capabilities

### Modified Capabilities
- `hermes-orchestration.operator-stint-artifacts`: operator stint workflows gain a deterministic sample/template input path.

## Impact

- **Files**: `src/cli.rs`, `docs/operator-policy.md`, OpenSpec artifacts.
- **APIs**: Adds a CLI subcommand under `operator-stint`.
- **Testing**: Unit tests, live CLI smoke generating a sample then feeding it to `operator-stint` and `review-schedule status`.
