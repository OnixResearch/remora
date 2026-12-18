## Why

Changebot can now plan review effects and validate them through a neutral dry-run contract, but the first concrete Forgejo/Gitea adapter still rejects review publication methods. Operators need a real provider-backed path for posting bounded review comments and summaries after explicit review planning.

## What Changes

- Implement Forgejo/Gitea review comment publication behind the neutral `ForgeClient::post_review_comment` boundary.
- Implement Forgejo/Gitea review summary publication behind `ForgeClient::submit_review`.
- Keep review patch publication unsupported until a provider-safe patch workflow exists.
- Add bounded request/response parsing, capability gates, token resolution ordering, and invalid-path tests.

## Impact

- Files: `crates/changebot-std/src/forgejo.rs`, docs, OpenSpec specs.
- APIs: no core API change; existing `ForgeClient` methods gain concrete Forgejo/Gitea behavior.
- Testing: focused Forgejo adapter tests, workspace checks, OpenSpec validation, flake check.
