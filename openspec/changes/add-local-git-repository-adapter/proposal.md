## Why

Not every repository lives on a forge, and some operator targets are bare remotes, local mirrors, or private Git servers. Changebot should still be useful for update/review evidence in those contexts without pretending a change request provider exists.

## What Changes

- Add a first-class Git-only repository adapter/capability mode.
- Separate git capabilities from forge change request capabilities in configs and receipts.
- Allow optional guarded branch push evidence while keeping publication disabled unless a forge adapter is configured.

## Capabilities

### New Capabilities
- Local Git-only repository operation.
- Manual-review artifact production without forge credentials.

### Modified Capabilities
- Forge integration gains explicit missing-capability status rather than ambient provider assumptions.

## Impact

- Files: `openspec/specs/forge-integration/spec.md`, repository config, git shell adapter, CLI docs.
- APIs: repository capabilities likely gain `git_only` or equivalent provider-neutral mode.
- Dependencies: no provider dependency; git remains shell-side.
- Testing: local repo fixtures, bare remote fixtures, no-forge negative tests.
