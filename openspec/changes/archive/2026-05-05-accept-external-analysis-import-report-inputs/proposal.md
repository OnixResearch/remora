## Why

Fresh operator dogfood showed a usability mismatch: `changebot external-analysis` emits `external-analysis-report.json`, but `radar-correlate` currently accepts only the normalized `changebot.external-analysis.v1` artifacts referenced by that report. Operators naturally chain the summary report path into the next command, so the radar correlation CLI should accept either input shape while preserving bounded validation and report-only behavior.

## What Changes

- Allow `radar-correlate` external-analysis sources to be either normalized `changebot.external-analysis.v1` artifacts or `external-analysis-report.json` import summaries.
- When a summary report is supplied, resolve its bounded `input.artifact_paths` entries and validate those normalized artifacts exactly as direct inputs.
- Preserve fail-closed behavior for malformed reports, missing referenced artifacts, oversized artifacts, and unsupported external-analysis schemas.

## Impact

- **Files**: `crates/changebot-std/src/radar_correlation_artifacts.rs`, CLI/operator docs, README.
- **APIs**: No new CLI flag; existing `external_analysis[].path` accepts one additional bounded JSON shape.
- **Testing**: Focused std/CLI radar correlation tests, live CLI smoke, OpenSpec validation, workspace check/clippy, diff checks.
