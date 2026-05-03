## Why

Hermes cron can invoke individual Changebot commands today, but operators still have to hand-wire report filenames between plan, apply, and publish. A scheduler-friendly command should persist bounded stage artifacts using deterministic names so cron jobs can archive, inspect, and chain runs without scraping stdout.

## What Changes

- Add a CLI orchestration command that runs bounded plan/apply stages from explicit inputs and writes report artifacts under an operator-provided state directory.
- Support optional scan evidence and optional publish dry-run/execute stage while preserving existing guarded apply and Forgejo/Gitea readiness policies.
- Emit a final JSON manifest containing every generated artifact path and stage status.

## Capabilities

### New Capabilities
- `hermes-orchestration.persisted-stage-reports`: scheduler-friendly persisted artifacts for Changebot stages.

### Modified Capabilities
- `hermes-orchestration.cli-service-first`: cron can use a single bounded orchestration command instead of shell-only path plumbing.

## Impact

- **Files**: `src/cli.rs`, README/operator docs/config docs, OpenSpec hermes orchestration spec.
- **APIs**: Adds `changebot orchestrate ...` CLI command.
- **Dependencies**: None expected.
- **Testing**: CLI unit tests for persisted artifacts and invalid mode combinations, focused cargo tests, full workspace checks, OpenSpec validation, and Nix flake check.
