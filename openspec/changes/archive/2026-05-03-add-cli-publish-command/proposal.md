## Why

Operators can produce guarded execution reports and Changebot can publish prepared ChangeRequest drafts through Forgejo/Gitea adapters, but there is no CLI command that connects those pieces into a bounded operator workflow.

## What Changes

- Add a `publish` CLI command that consumes an `apply --execute` report and an explicit operator config.
- Support a dry-run mode that validates evidence without contacting a provider.
- Support an execute mode that publishes through the configured Forgejo/Gitea adapter.
- Keep provider publication opt-in, bounded, and secret-safe.

## Impact

- **Files**: `src/cli.rs`, `crates/changebot-std/src/forgejo.rs`, docs, OpenSpec specs.
- **APIs**: Adds cron-safe `changebot publish` CLI UX.
- **Dependencies**: May add a bounded HTTP client dependency for the real provider transport.
- **Testing**: Unit tests for dry-run, disabled publication, and provider config validation; Rust/OpenSpec verification.
