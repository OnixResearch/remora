## Why

Changebot can plan and publish review feedback from a serialized `CodeReviewInput`, but operators still need an external script to fetch provider change-request metadata and diff observations. A bounded Forgejo/Gitea retrieval path closes that shell gap while preserving the pure `changebot-core` boundary.

## What Changes

- Add an explicit review retrieval CLI path that reads enabled Forgejo/Gitea config and a change-request id.
- Fetch provider change-request metadata and raw diff through bounded authenticated requests.
- Map provider data into neutral `CodeReviewInput` JSON for the existing `changebot review` pipeline.

## Impact

- Files: `crates/changebot-std/src/forgejo.rs`, `crates/changebot-std/src/shell.rs`, `src/cli.rs`, docs, OpenSpec.
- APIs: new shell-side retrieval structures and CLI command.
- Testing: provider request mapping, bounded diff parsing, missing config/token/repository failures, CLI output validation, full workspace checks.
