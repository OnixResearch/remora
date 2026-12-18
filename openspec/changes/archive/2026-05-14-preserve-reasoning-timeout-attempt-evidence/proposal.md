## Why

A live Tile `review-schedule --execute --reasoning-execute` run reached GitHub PR discovery/fetch and started the configured Clankers reasoning path with Qwen fallback, but the fallback process timed out after roughly the configured reasoning timeout. The resulting schedule artifacts failed closed, yet they reported an empty `reasoning_attempts` array and no `reasoning_report_path`, even though a reasoning process was attempted. Operators need durable timeout/fallback attempt evidence without scraping process tables or terminal output.

## What Changes

- Preserve bounded reasoning attempt records when a primary or fallback reasoning process times out, exits nonzero, or fails validation.
- Emit a reasoning report artifact for failed attempts when request extraction succeeded.
- Project failed attempt evidence into schedule item, schedule report, rollup, status, and dashboard artifacts.
- Keep fail-closed behavior: failed reasoning still marks the run failed and does not publish or mutate downstream state.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: reasoning execution reports must include attempted-but-failed primary/fallback evidence.

## Impact

- **Files**: likely `src/cli/operator_review.rs`, `crates/changebot-std/src/reasoning.rs`, tests/fixtures for review scheduling and reasoning clients.
- **APIs**: additive JSON fields/records only; existing route fields remain stable.
- **Dependencies**: none expected.
- **Testing**: fake reasoner timeout/nonzero fixtures plus a token-free schedule smoke that shows failed-attempt counts without invoking real providers.
