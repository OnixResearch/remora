## Why

Changebot’s review and operator infrastructure is ahead of its Dependabot-like update execution path. Operators need a concrete, bounded flow from dependency discovery through update branch/check evidence even when no forge is available.

## What Changes

- Specify the dependency-update execution lifecycle: discover, select, apply, commit, check, and prepare a neutral change request draft.
- Keep forge publication optional so local Git-only repositories can still receive value.
- Require bounded diagnostics and rollback/failure evidence.

## Capabilities

### New Capabilities
- Guarded dependency update execution.
- Publication-ready draft output independent of forge availability.

### Modified Capabilities
- Dependency update planning moves from discovery-only rails toward operator-ready execution evidence.

## Impact

- Files: `openspec/specs/dependency-updates/spec.md`, update adapters, git/check shell modules, CLI docs.
- APIs: likely adds or extends update apply/orchestrate commands and receipts.
- Dependencies: no core I/O; shell invokes package managers and git.
- Testing: manifest fixtures, fake update commands, rollback tests, local Git-only smoke.
