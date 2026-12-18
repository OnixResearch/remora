## Why

Changebot can now prepare and optionally push guarded change branches, but publication dry-runs do not yet fail closed when a configured provider needs the branch to exist remotely. Operators should learn this before token resolution or provider calls.

## What Changes

- Add provider-aware publish readiness validation for Forgejo/Gitea reports.
- Require pushed-ref evidence for providers that publish by opening a change request from a remote branch.
- Reject mismatches between configured provider head branch, prepared draft branch, pushed ref, and commit evidence before any forge call.
- Add an end-to-end apply/pushed-ref/publish dry-run fixture that exercises saved apply-report publication without credentials.

## Capabilities

### Modified Capabilities
- `dependency-updates`: guarded apply-to-publish workflows validate remote branch readiness evidence before publication.

## Impact

- **Files**: `src/cli.rs`, `crates/changebot-std/src/publication.rs`, docs, specs.
- **APIs**: publication validation gains an explicit pushed-ref requirement where provider policy requires it.
- **Dependencies**: none.
- **Testing**: focused CLI/publication tests, workspace cargo checks, OpenSpec validation, Nix flake check.
