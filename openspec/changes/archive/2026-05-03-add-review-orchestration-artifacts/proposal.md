## Why

Changebot can fetch review inputs, plan review runs, execute Hermes review requests, and publish review comments, but scheduler operators still need to stitch those commands together manually. A single cron-safe review orchestration command should persist fixed artifacts for each stage just like dependency update orchestration.

## What Changes

- Add a review orchestration CLI path that writes fixed state-dir artifacts for review input, review report, Hermes requests/report, publication report, and a top-level orchestration report.
- Support provider-backed fetch by change-request id or a precomputed review input file.
- Keep Hermes and publication stages explicit opt-ins.

## Impact

- Files: `src/cli.rs`, docs, OpenSpec code-review spec.
- APIs: new CLI command only; no core I/O.
- Testing: targeted CLI tests, workspace Rust checks, OpenSpec validation, Nix flake check.
