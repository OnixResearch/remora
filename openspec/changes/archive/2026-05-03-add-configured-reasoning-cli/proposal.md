## Why

Operators can currently select Hermes-compatible or Clankers-compatible reasoning CLI templates with flags such as `--cli clankers --binary ./clankers`. Scheduled cron runs should not have to repeat those flags manually; the exported operator config should carry the default reasoning CLI profile while still preserving command-line overrides for one-off runs.

## What Changes

- Add operator config fields for bounded reasoning CLI defaults.
- Wire config defaults into `changebot hermes`, dependency-update orchestration, review orchestration, and scheduled review execution.
- Preserve typed JSON validation and command-template seams; config chooses a profile/template, not an unbounded shell string.

## Impact

- **Files**: `src/cli.rs`, Nickel config/schema/defaults, docs, hermes orchestration spec.
- **APIs**: operator JSON gains a `reasoning` section.
- **Testing**: Rust config validation and CLI/orchestration dry-run tests plus Nickel export/typecheck.
