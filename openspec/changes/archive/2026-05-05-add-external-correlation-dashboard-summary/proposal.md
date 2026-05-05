## Why

Radar correlation already preserves detailed `external_correlations`, but operator dashboards still need to open the full report to see which external tools contributed evidence and why. A compact bounded dashboard summary makes cron/operator status more actionable while preserving report-only authority.

## What Changes

- Add bounded external-analysis summary fields to `radar-correlation-dashboard.json`.
- Summarize external observation/correlation counts, distinct correlated candidates, tool-kind counts, match-reason counts, and top candidate ids.
- Keep the full detailed `external_correlations` in the report artifact; dashboard fields remain compact and secret-safe.

## Impact

- **Core/std models**: extend radar dashboard data shape and populate external summary from artifact correlations.
- **CLI/docs**: document dashboard external-analysis summary fields and demo smoke expectations.
- **Testing**: add focused tests for direct artifact and generated demo outputs; run OpenSpec/Rust/Nix checks.
