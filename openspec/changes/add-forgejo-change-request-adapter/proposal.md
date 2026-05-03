## Why

Changebot can now prepare deterministic ChangeRequest draft evidence from guarded isolated update execution, but it still stops before publishing to any real forge. The next high-ROI slice is a first provider adapter that proves the neutral `ForgeClient` contract can publish without leaking provider terminology into `changebot-core`.

Forgejo/Gitea is the preferred first adapter because it exercises a real hosted-forge HTTP workflow while keeping the product posture forge-neutral and self-host friendly.

## What Changes

- **Forgejo/Gitea adapter**: Add a `changebot-std` shell adapter that maps neutral ChangeRequest drafts to Forgejo/Gitea pull-request API calls behind the existing `ForgeClient` trait.
- **Publication gate**: Add CLI/config wiring that requires explicit adapter selection, base/head metadata, and credentials before non-dry-run publishing.
- **Contract coverage**: Reuse the neutral in-memory forge contract as the behavioral baseline and add provider mapping tests with a fake HTTP transport.
- **Evidence**: Preserve bounded request/response evidence in execution reports without logging secrets.

## Capabilities

### Modified Capabilities

- `forge-integration.multiple-adapters`: Adds the first concrete provider adapter.
- `forge-integration.capability-negotiation`: Requires provider capability mapping and fail-closed unsupported feature handling.
- `dependency-updates.executable-update-effects`: Allows prepared ChangeRequest drafts to be published only after guarded execution evidence exists.

## Impact

- **Files**: `crates/changebot-std/src/`, `src/cli.rs`, `config/changebot/`, `docs/operator-policy.md`, tests, and OpenSpec specs.
- **APIs**: Existing neutral shell trait remains the boundary; provider-specific API types stay inside `changebot-std`.
- **Dependencies**: May add an HTTP client or transport trait dependency only in `changebot-std`/root shell, not `changebot-core`.
- **Testing**: Validate OpenSpec; run provider mapping unit tests, CLI invalid-path tests, `cargo test -p changebot-std`, `cargo test -p changebot`, workspace check/clippy/nextest, and `nix flake check -L` once code is implemented.
