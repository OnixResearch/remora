## Context

`review-schedule` now writes `review-schedule-report.json`, `review-schedule-rollup.json`, and `review-schedule-index.json`. Operators still need to know exact filenames and parse full rollups for common status dashboards.

## Decisions

### Subcommand shape

Choice: implement `review-schedule summarize --state-dir <dir>` as a subcommand branch inside `run_review_schedule`.

Rationale: it keeps schedule operations grouped without creating another top-level command and avoids changing the existing dry-run/execute exact-one-mode validation.

### Data source

Choice: read only `review-schedule-index.json` plus the latest rollup path referenced by the index.

Rationale: the index is the retention-safe discovery surface. The summarize command must not scan `runs/` or read child provider artifacts.

### Output

Choice: emit bounded JSON with selected status counts, dashboard count, finding/escalation/comment/anchor totals, reason-code counts, and latest artifact paths.

Rationale: downstream cron dashboards can render this directly without parsing raw artifacts or provider details.

## Risks

- Stale index paths can point at missing rollups. Mitigation: fail closed before partial output.
- Future rollup fields may grow. Mitigation: summary intentionally selects stable bounded fields.
