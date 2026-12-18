## Why

Operators can now audit which primary reasoning route and fallback profiles are configured for a scheduled review run, but the artifacts do not distinguish configured fallback availability from actual runtime fallback behavior. When a primary reasoning provider fails or is quota-blocked, cron dashboards need durable evidence showing whether a fallback was attempted, why it was attempted, and which attempt produced or failed to produce the accepted typed response.

## What Changes

- Add bounded reasoning-attempt evidence for primary and fallback executions.
- Surface the attempt evidence in existing reasoning/schedule artifacts without exposing prompts, credentials, raw provider payloads, or unbounded stderr.
- Preserve dry-run behavior as validation-only evidence and keep configured fallback lists visible separately from runtime attempt outcomes.

## Capabilities

### Modified Capabilities
- `hermes-orchestration.reasoning-fallback-profiles`: distinguish configured fallback routing from actual primary/fallback attempt results in operator artifacts.

## Impact

- **Files**: likely `changebot-std` reasoning runner/report DTOs, review orchestration artifact writers, schedule report aggregation, docs/examples, and focused Nix/script tests.
- **APIs**: JSON artifacts gain bounded additive fields for reasoning attempt evidence.
- **Dependencies**: none expected.
- **Testing**: unit/CLI tests with fake primary failure plus fallback success/failure, dry-run artifact tests, and a token-free Nix check or script proving schedule artifacts expose attempt evidence.
