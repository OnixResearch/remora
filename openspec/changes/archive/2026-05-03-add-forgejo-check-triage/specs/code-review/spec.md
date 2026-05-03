## MODIFIED Requirements

### Requirement: Code Review Workflow [r[code-review.workflow]]
The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, bounded deterministic findings, and bounded CI/check/status failure observations from supported provider adapters; produces bounded review findings/comments/summaries; may request Hermes reasoning for complex diffs and CI failures; and can escalate low-confidence or exhausted-repair cases without publishing unsafe comments.

#### Scenario: Provider check failures produce triage effects [r[code-review.workflow.scenario.provider-check-failures]]
- GIVEN a bounded code review input containing failed check or status observations below the repair attempt limit
- WHEN the review plan is created
- THEN the plan MUST include bounded Hermes CI-failure explanation requests for those failures
- AND the plan MUST reject failures whose log excerpts exceed configured CI log bounds
