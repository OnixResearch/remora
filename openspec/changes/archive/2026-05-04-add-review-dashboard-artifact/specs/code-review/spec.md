## ADDED Requirements

### Requirement: Review orchestration dashboard artifact [r[code-review.review-dashboard-artifact]]

Review orchestration MUST write a bounded consolidated dashboard artifact that summarizes review, inline-anchor coverage, and optional publication routing evidence without storing provider secrets, raw provider payloads, or provider-specific position data.

#### Scenario: Dashboard joins fixed review artifacts [r[code-review.review-dashboard-artifact.scenario.fixed-artifacts]]

- GIVEN review orchestration has produced review, inline-anchor coverage, and publication reports
- WHEN the orchestration finishes
- THEN it MUST write `review-dashboard.json`
- AND the dashboard MUST include source artifact paths and bounded counts for findings, effects, escalation reason codes, inline-anchor totals, and publication routing reason codes
- AND the orchestration report MUST include the dashboard artifact path
