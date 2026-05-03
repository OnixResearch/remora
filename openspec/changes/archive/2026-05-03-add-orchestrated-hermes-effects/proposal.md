## Why

Changebot can now execute a single serialized Hermes request, but scheduler runs still only persist plan/apply/publish artifacts. Operators need orchestration to discover saved `AskHermes` effects from a generated plan and optionally validate or execute them in the same fixed state directory without scraping stdout or inventing paths.

## What Changes

- Add orchestration artifacts for extracted Hermes requests.
- Add explicit orchestration flags to dry-run or execute Hermes reasoning effects.
- Persist bounded per-request Hermes reports with the existing typed validation semantics.

## Impact

- Files: `src/cli.rs`, docs, Hermes orchestration spec.
- APIs: additive CLI flags under `changebot orchestrate`.
- Testing: CLI dry-run artifact tests, focused Rust tests, OpenSpec validation, full workspace verification.
