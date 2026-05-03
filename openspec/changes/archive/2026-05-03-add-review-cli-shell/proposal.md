## Why

Changebot has pure code-review planning and bounded Hermes execution, but operators do not yet have a scheduler-friendly shell command for a change-request review run. The next slice should expose review planning, Hermes review request execution, and dry-run publication evidence through the CLI without adding provider-specific review APIs yet.

## What Changes

- Add a `changebot review` command that consumes a bounded `CodeReviewInput` JSON file.
- Emit deterministic review plans and fixed Hermes request/report data.
- Support dry-run validation of review publication effects without forge provider calls.
- Keep real forge comment submission deferred until provider-specific review endpoints are implemented.

## Impact

- Files: `src/cli.rs`, docs, code-review OpenSpec.
- APIs: new CLI command only.
- Testing: CLI unit tests, workspace Rust checks, OpenSpec validation, flake check.
