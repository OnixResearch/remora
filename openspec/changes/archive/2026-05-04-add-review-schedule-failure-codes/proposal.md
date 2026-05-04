## Why

Cron notifications need stable machine-readable failure categories instead of parsing human error text from scheduled review artifacts.

## What Changes

- Add bounded schedule failure classification fields to scheduled review item, rollup, and summary artifacts.
- Classify known failure families as config, lock contention, provider, child review, or other.
- Preserve existing human `error` text for operators while giving dashboards stable code/count rows.

## Impact

- Files: `src/cli.rs`, docs, code-review OpenSpec.
- Testing: focused schedule failure-code tests plus full Rust/OpenSpec/Nix verification.
