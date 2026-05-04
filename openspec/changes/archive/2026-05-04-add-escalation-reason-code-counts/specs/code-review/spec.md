## MODIFIED Requirements

### Requirement: Review report escalation note summary [r[code-review.report-escalation-notes]]

Review report artifacts MUST expose bounded escalation-note summaries derived from review planning effects so operators can audit fallback and escalation reasons without inspecting raw effects. Each note MUST include a stable machine-readable reason code, and the report MUST include bounded aggregate counts by reason code for dashboard consumers.

#### Scenario: Report exposes escalation notes [r[code-review.report-escalation-notes.scenario.review-report]]

- GIVEN a review plan emits an escalation effect
- WHEN `changebot review` writes or prints `review-report.json`
- THEN the report MUST include an escalation note with the reason, machine-readable reason code, and bounded finding metadata
- AND the report MUST include bounded aggregate counts by machine-readable reason code
- AND the report MUST NOT include provider secrets or provider-specific position payloads in the note or aggregate counts
