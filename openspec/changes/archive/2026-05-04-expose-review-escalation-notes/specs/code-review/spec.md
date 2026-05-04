## ADDED Requirements

### Requirement: Review report escalation note summary [r[code-review.report-escalation-notes]]

Review report artifacts MUST expose bounded escalation-note summaries derived from review planning effects so operators can audit fallback and escalation reasons without inspecting raw effects.

#### Scenario: Unanchored inline fallback note is visible [r[code-review.report-escalation-notes.unanchored-inline]]

- GIVEN review planning emits an escalation because a requested inline comment could not be anchored
- WHEN the CLI writes a review report artifact
- THEN the report MUST include an escalation note with the reason and bounded finding metadata
- AND the report MUST NOT include provider secrets or provider-specific position payloads in the note

#### Scenario: No escalation effects [r[code-review.report-escalation-notes.empty]]

- GIVEN review planning emits no escalation effects
- WHEN the CLI writes a review report artifact
- THEN the report MUST include an empty escalation-note list and zero count
