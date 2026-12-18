## Why

Changebot can now carry forge-neutral inline review anchors and publish true inline comments on GitHub. Forgejo/Gitea currently keeps falling back to issue-thread comments even when neutral anchor metadata is present. The provider API exposes explicit pull-review endpoints with path plus old/new line positions, so Changebot can support them behind the existing shell adapter without changing the deterministic core.

## What Changes

- Add a bounded Forgejo/Gitea inline review-comment publication path for anchored review comments.
- Preserve issue-thread fallback when anchor metadata is absent or inline capability is disabled.
- Parse bounded right-side inline anchors from Forgejo/Gitea diffs when the pull head commit SHA is known.

## Capabilities

### Modified Capabilities
- `forge-integration`: Forgejo/Gitea adapter can publish anchored inline review comments when capability/config and anchor metadata are explicit.
- `code-review`: provider diff metadata can supply anchors for Forgejo/Gitea as well as GitHub.

## Impact

- **Files**: `crates/changebot-std/src/forgejo.rs`, docs, OpenSpec specs.
- **APIs**: No core or CLI compatibility break; provider shell request mapping expands.
- **Testing**: Unit tests for request mapping, fallback, and diff anchor parsing; workspace checks and OpenSpec validation.
