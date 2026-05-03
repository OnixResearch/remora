## Why

Changebot already models Hermes reasoning as bounded `AskHermes` effects and validates typed response schemas, but the shell has no concrete client that invokes Hermes. Operators need a fail-closed CLI/shell path that can execute one saved Hermes request from cron/service workflows without moving model calls into `changebot-core`.

## What Changes

- Add a concrete `changebot-std` Hermes CLI client behind the existing `HermesClient` trait.
- Add a bounded root CLI command for validating or executing a serialized `HermesRequest` through `hermes --oneshot`.
- Validate the returned typed JSON with existing `changebot-core` Hermes response validators before exposing a shell observation/report.

## Capabilities

### Modified Capabilities
- `hermes-orchestration.validated-effects`: Shell can now execute Hermes effects through the Hermes CLI with explicit bounds and schema validation.

## Impact

- **Files**: `crates/changebot-std/src/hermes.rs`, `crates/changebot-std/src/shell.rs`, `src/cli.rs`, docs, OpenSpec.
- **APIs**: Adds shell client structs and a `changebot hermes` CLI command.
- **Testing**: Unit tests for fake command runner, invalid JSON, oversized output, dry-run, and CLI mode validation; cargo/clippy/nextest/OpenSpec/Nix checks.
