## Why

Pipeline and config diagnostics are now structured JSON and CI can ingest JUnit pass/fail, but code-quality platforms need SARIF to surface actionable diagnostics with stable rule IDs and artifact locations.

## What Changes

- Add a read-only `changebot pipeline sarif --input <report.json> [--output <report.sarif>]` command.
- Accept authoritative Changebot JSON diagnostic receipts from `config lint`, `pipeline lint`, and `pipeline run`.
- Emit bounded SARIF 2.1.0 derived only from existing receipt diagnostics.
- Preserve existing lint/run/summarize/JUnit semantics; SARIF export is an adapter artifact only.

## Out of Scope

- Parsing JUnit or human text as source of truth.
- Re-running pipeline stages or config lint.
- Uploading SARIF to a forge/CI provider.
- Adding new diagnostic semantics beyond existing receipt fields.

## Verification

- Unit tests for config-lint, pipeline-lint, and failed pipeline-run SARIF exports.
- Nickel pipeline dogfood emits a SARIF artifact alongside JSON/JUnit/summary outputs.
- OpenSpec strict validation, Rust tests/check/clippy/nextest, `nix flake check -L`, and `git diff --check`.
