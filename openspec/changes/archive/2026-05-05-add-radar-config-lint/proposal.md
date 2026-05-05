## Why

Operators have repeatedly hit stale or miswired radar/Tiger Style/external-analysis config JSON before running the full pipeline. Existing sample/demo commands reduce new mistakes, but there is no cheap preflight command for configs that already exist.

## What Changes

- Add a scheduler-friendly config lint command that reads explicit config files and validates known radar-related config shapes without running scanners, reasoning backends, external tools, or correlation.
- Report deterministic JSON findings with accepted config kind, input path, status, and bounded diagnostics.
- Cover the config shapes used by the radar pipeline: `extraction-radar`, `tigerstyle-radar`, `external-analysis`, and `radar-correlate`.

## Capabilities

### New Capabilities
- `hermes-orchestration.radar-config-lint`: operator preflight validation for radar pipeline configs.

### Modified Capabilities
- `hermes-orchestration.cli-service-first`: the CLI gains a read-only preflight command usable by cron/operators before executing pipeline stages.

## Impact

- **Files**: `src/cli.rs`, docs, and OpenSpec delta/archive files.
- **APIs**: New `changebot config lint --kind <kind> --input <config.json>` CLI mode.
- **Dependencies**: None.
- **Testing**: focused CLI tests for valid demo configs and stale Tiger Style policy failure, plus package checks/clippy and OpenSpec validation.
