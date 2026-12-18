## Why

The manual audit found issues that Changebot dogfooding should have surfaced: unsafe reasoning subprocess seams, unbounded command output capture, shell-string execution, CLI UX drift, and stale pipeline/artifact assumptions. Green unit tests and clippy are not enough if the dogfood loop only proves happy-path report generation.

## What Changes

- Add deterministic dogfood review checks that scan the repository for high-risk review patterns and fail when new untriaged instances appear.
- Track known debt as an explicit bounded baseline so dogfood reports current weaknesses without silently allowing regressions.
- Add process-level CLI UX checks for discoverability and fail-closed option behavior.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: Reasoning/scheduling dogfood must include adversarial review signals, not only typed response validation.
- `architecture`: Shell-boundary dogfood must include static and black-box checks for risky effect execution and operator UX drift.

## Impact

- **Files**: OpenSpec change artifacts, a repo-local dogfood review checker, baseline config, and Nix check wiring.
- **APIs**: No public API changes are required for the first slice.
- **Dependencies**: No new Rust dependencies; the checker uses Python from Nix.
- **Testing**: Run the dogfood review checker, workspace tests/clippy, OpenSpec validation, and Nix check for the new gate.
