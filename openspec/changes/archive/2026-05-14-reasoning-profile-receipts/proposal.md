## Why

Changebot can now select named reasoning profiles for primary and fallback routing, but schedule-level operator receipts only expose aggregate attempt counts. Operators should be able to confirm Qwen/Clankers routing from `review-schedule summarize` and `review-schedule status` without opening raw per-run artifacts.

## What Changes

- Add bounded reasoning profile route/result summaries to schedule rollup, summarize, and status JSON receipts.
- Preserve existing per-run route and attempt evidence while aggregating selected primary profile, configured fallback profiles, accepted profiles, and failed attempted profiles.
- Add token-free fixture coverage for Qwen primary and fallback receipt visibility.

## Impact

- Files: CLI schedule receipt DTOs, rollup/status/summarize builders, tests, OpenSpec docs.
- APIs: additive JSON fields only.
- Testing: focused Rust tests, config lint, Nickel typecheck, workspace checks, OpenSpec validation.
