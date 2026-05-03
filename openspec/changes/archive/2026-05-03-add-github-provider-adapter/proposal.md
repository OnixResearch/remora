## Why

Changebot already has forge-neutral ChangeRequest planning plus Forgejo/Gitea shell adapters. Operators also need a GitHub provider path while preserving the same neutral core model and fail-closed publication/review behavior.

## What Changes

- Add a GitHub shell adapter behind the existing `ForgeClient` boundary.
- Wire operator config provider selection for GitHub without changing core terminology.
- Support bounded ChangeRequest publication, review input retrieval, and review comment/summary publication with GitHub API mappings.

## Capabilities

### Modified Capabilities
- `forge-integration`: Adds GitHub as another replaceable shell adapter.

## Impact

- **Files**: `changebot-std` adapter module, CLI config/wiring, docs/specs.
- **APIs**: Operator config accepts `provider: "GitHub"` with explicit `github` configuration.
- **Testing**: Adapter mapping tests, CLI config validation tests, focused package tests, workspace checks.
