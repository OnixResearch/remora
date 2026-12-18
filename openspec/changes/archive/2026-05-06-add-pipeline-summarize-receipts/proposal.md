## Why

Pipeline runs now emit authoritative JSON receipts and optional JUnit XML, but operators still need a compact terminal-friendly summary without opening raw artifacts or relying on CI UI parsing.

## What Changes

- Add `changebot pipeline summarize --input <pipeline-run-report.json> [--format json|text] [--output <summary>]`.
- Read only the bounded authoritative `PipelineRunReport` JSON receipt.
- Emit a compact status summary with aggregate status, stage counts, skipped count, diagnostic count, and one bounded line per stage.
- Preserve JSON as the source of truth and keep summarize read-only.

## Capabilities

### New Capabilities
- `pipeline-summarize-receipts`: Operators can summarize pipeline run receipts in terminal or cron logs.

### Modified Capabilities
- `pipeline-run-manifest`: Adds a read-only follow-up inspection command for run receipts without altering execution semantics.

## Impact

- **Files**: `src/cli.rs`, docs, dogfood script, OpenSpec hermes orchestration spec.
- **APIs**: New CLI subcommand under `pipeline`.
- **Dependencies**: No new dependencies.
- **Testing**: Unit tests over success, resume/skipped, and failure receipts; dogfood summary over Nickel pipeline run report; OpenSpec validation; Rust checks.
