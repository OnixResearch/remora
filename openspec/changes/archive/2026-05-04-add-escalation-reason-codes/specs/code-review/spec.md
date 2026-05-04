## MODIFIED Requirements

### Requirement: Review report escalation note summary [r[code-review.report-escalation-notes]]

Review report artifacts MUST expose bounded escalation-note summaries derived from review planning effects so operators can audit fallback and escalation reasons without inspecting raw effects. Each note MUST include a machine-readable bounded reason code in addition to human-readable reason text.

#### Scenario: Unanchored inline fallback note is visible [r[code-review.report-escalation-notes.unanchored-inline]]

- GIVEN review planning emits an escalation because a requested inline comment could not be anchored
- WHEN the CLI writes a review report artifact
- THEN the report MUST include an escalation note with the reason, a stable machine-readable reason code, and bounded finding metadata
- AND the report MUST NOT include provider secrets or provider-specific position payloads in the note

#### Scenario: Unknown reason remains bounded [r[code-review.report-escalation-notes.unknown-code]]

- GIVEN review planning emits an escalation reason without a recognized stable code
- WHEN the CLI writes a review report artifact
- THEN the note MUST use a bounded unknown reason code
- AND it MUST preserve the human-readable reason text
