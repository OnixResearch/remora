## Context

`review-orchestrate` writes a bounded per-run `review-dashboard.json`. `review-schedule` writes a queue-level report listing runs, but dashboard consumers would need to parse each run directory to build totals.

## Decision

Add `ReviewScheduleRollupReport` in the CLI/report layer. It derives status totals from `ReviewScheduleRunReport` and reads bounded `ReviewDashboardReport` artifacts referenced by successful runs. Missing dashboard paths are skipped rather than inferred.

The rollup is written as `review-schedule-rollup.json` and its path is exposed by `ReviewScheduleReport`.

## Risks

- Missing or malformed per-run dashboards could fail a whole schedule. Mitigation: only read dashboards for successful runs with explicit dashboard paths; parser errors remain fail-closed because they indicate corrupt own artifacts.
- Aggregate overflow. Mitigation: use bounded `u32` checked accumulation helpers.
