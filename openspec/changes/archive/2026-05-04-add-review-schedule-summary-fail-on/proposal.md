## Why

Cron operators need a direct exit-code gate over scheduled review summaries without writing one-off JSON parsers in every cron wrapper.

## What Changes

- Add bounded `review-schedule summarize --fail-on <selector>[,<selector>...]` selectors.
- Selectors cover aggregate failed-run presence and stable schedule failure codes.
- Invalid selectors fail closed before emitting misleading success output.

## Impact

- Files: `src/cli.rs`, docs, code-review spec.
- Verification: focused CLI tests, full cargo/check/clippy/nextest, OpenSpec validation, Nix flake check.
