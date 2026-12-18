## Why

Changebot's shell now supports Hermes and Clankers through bounded reasoning CLI templates, but several std-shell types still carry historical `Hermes*` names. That naming makes the interface seam look Hermes-specific even when the selected profile is Clankers.

## What Changes

- Rename effectful shell/client/config/runner types from `Hermes*` to neutral `Reasoning*` names.
- Keep core `HermesRequest`/`HermesResponse` schema names and existing JSON artifact field names stable for compatibility.
- Keep existing CLI flags and artifact paths stable while making implementation seams neutral.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: The external reasoning shell interface is named neutrally while preserving current CLI/config behavior.

## Impact

- **Files**: `changebot-std` shell/reasoning modules, CLI internal naming, docs, OpenSpec.
- **APIs**: Internal Rust shell API names change to `Reasoning*`; core JSON schemas and CLI compatibility remain unchanged.
- **Testing**: Run focused reasoning/CLI tests, workspace checks, OpenSpec validation, and flake checks.
