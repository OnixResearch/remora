## Why

`changebot config lint` can now catch semantic artifact handoff mistakes before runtime, but failed invocations still primarily expose human error text. Cron and dashboard operators need stable diagnostic codes, fields, artifact roles, and paths so they can route failures without parsing prose.

## What Changes

- Extend config lint reports with structured diagnostic objects instead of opaque strings.
- Add an explicit report-output path so failed lint invocations can still persist machine-readable JSON while returning nonzero.
- Keep lint read-only and bounded; do not run pipeline stages or infer replacement paths.

## Impact

- **Files**: `src/cli.rs`, README/operator docs, OpenSpec hermes-orchestration spec.
- **APIs**: `changebot config lint --output <report.json>` persists success or failure reports.
- **Testing**: focused config-lint tests, live radar-demo mismatch smoke, OpenSpec strict validation, Rust workspace checks.
