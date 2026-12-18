## Why

Changebot can plan bounded review effects and the Forgejo/Gitea adapter can publish review comments and summaries, but the root `changebot review` command still stops at neutral `--publish-dry-run`. Operators need an explicit execute mode that publishes planned review feedback through configured providers without ambient defaults.

## What Changes

- Add guarded `changebot review --publish-execute` mode.
- Require explicit provider config, repository match, and supported review effects before token resolution or provider calls.
- Keep dry-run token-free and provider-free.
- Report bounded neutral publication evidence for posted comments and submitted summaries.

## Impact

- Files: `src/cli.rs`, docs, config docs, OpenSpec code-review spec.
- Tests: CLI invalid-path and dry-run/execute gating tests plus existing Forgejo adapter tests.
