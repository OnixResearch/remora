## Why

Dogfooding the full radar pipeline showed that hand-authoring `tigerstyle-radar` configs is error-prone: stale examples used invalid profile casing and old threshold field names. `operator-stint sample` and `radar-correlate sample` already reduce this class of operator mistakes.

## What Changes

- Add `changebot tigerstyle-radar sample` to emit a conservative valid Tiger Style radar config.
- Support stdout mode for direct JSON and `--output <config.json>` mode with a small JSON report.
- Keep the command side-effect bounded: it uses explicit paths/options, validates generated bounds/policy, and does not run Tiger Style, read fixtures, inspect repositories, or require credentials.
- Update operator docs and CLI help with copyable sample usage.

## Capabilities

### New Capabilities
- `hermes-orchestration.tigerstyle-radar-sample-config`: Operators can generate valid `tigerstyle-radar` config JSON without memorizing serde enum names or threshold field names.

### Modified Capabilities
- `hermes-orchestration.tigerstyle-quality-reasoning`: Tiger Style radar orchestration gains an adjacent sample subcommand for config generation; the existing run path remains unchanged.

## Impact

- **Files**: `src/cli.rs`, README/operator docs, OpenSpec hermes-orchestration spec.
- **APIs**: CLI-only subcommand addition under `tigerstyle-radar sample`.
- **Dependencies**: None.
- **Testing**: Focused CLI tests, sample→tigerstyle-radar acceptance smoke, OpenSpec validation, workspace check/clippy, and full Nix gates before archive.
