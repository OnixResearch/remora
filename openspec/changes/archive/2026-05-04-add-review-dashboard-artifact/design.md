## Context

`review-orchestrate` already writes `review-report.json`, `inline-anchor-coverage.json`, optional `review-publish-report.json`, and an orchestration report listing artifact paths. Dashboards need a bounded summary without parsing nested plan/effect payloads.

## Decisions

### 1. CLI/report-layer dashboard artifact

**Choice:** Build `ReviewDashboardReport` in `src/cli.rs` from the already constructed report structs and write it as `review-dashboard.json`.

**Rationale:** The dashboard is operator-facing presentation evidence, not deterministic core planning behavior.

**Alternative:** Put dashboard aggregation in `changebot-core`. Rejected because it would mix shell artifact concerns into the pure core.

### 2. Stable bounded summary fields

**Choice:** Include paths to source artifacts plus counts already exposed in stable reports: findings, effects, escalation note count, escalation reason-code counts, anchor totals/side counts, and optional publication routing counts.

**Rationale:** This gives dashboards enough data without raw provider payloads, secrets, or provider-specific positions.

## Risks / Trade-offs

- **Schema duplication:** The dashboard duplicates selected counts from source artifacts. Mitigate by constructing it from typed report values in one helper.
- **Artifact count drift:** Update orchestration stage counts and tests in the same slice.
