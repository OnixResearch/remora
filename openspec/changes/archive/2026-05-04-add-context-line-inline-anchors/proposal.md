## Why

Changebot can attach review comments to changed addition lines, but reviewers often need comments on unchanged context lines adjacent to a change. Without provider-side context-line anchor evidence, the core must either skip those comments or rely on summary fallback even when the provider diff exposes an explicit safe target line.

## What Changes

- Parse unified diff context lines into bounded neutral inline anchors for supported providers.
- Preserve addition anchors and existing bounds/fallback behavior.
- Keep deletion-only lines unsupported for inline publication unless a future slice models old-side provider semantics explicitly.

## Capabilities

### Modified Capabilities
- `code-review.findings-comments`: observed diff context can provide explicit inline anchors for matching findings.
- `forge-integration.github-change-request-adapter`: GitHub diff parsing records context-line anchors.
- `forge-integration.forgejo-change-request-adapter`: Forgejo/Gitea diff parsing records context-line anchors.

## Impact

- **Files**: `crates/changebot-std/src/github.rs`, `crates/changebot-std/src/forgejo.rs`, docs/specs.
- **Testing**: provider diff parser tests for context anchors, bounds, and focused/full Rust checks.
