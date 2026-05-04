## MODIFIED Requirements

### Requirement: Review Findings and Comments [r[code-review.findings-comments]]

Review output MUST distinguish deterministic findings, Hermes-assisted findings, human escalation notes, and forge publication effects. Comments MUST reference neutral file paths and line ranges without provider-specific position arithmetic. When inline comments are requested and summary fallback is allowed, unanchored findings MUST produce bounded escalation evidence explaining that the requested inline comment could not be anchored.

#### Scenario: Matching inline anchor is attached [r[code-review.findings-comments.scenario.inline-anchor-attached]]

- GIVEN a deterministic finding with a file path and one-based line range
- AND the diff observation contains matching bounded inline anchors for that path and line range, including addition, unchanged context, or supported deletion-side anchors
- WHEN review planning emits a comment effect
- THEN the comment MUST include the matching neutral inline anchor metadata
- AND the summary fallback MAY still include the finding for aggregate review context

#### Scenario: Missing inline anchor escalates fallback [r[code-review.findings-comments.scenario.missing-inline-anchor-escalates]]

- GIVEN inline comments are requested and summary fallback is allowed
- AND a deterministic finding has a file path and one-based line range
- AND the diff observation has no matching inline anchor for the finding
- WHEN review planning falls back to summary output
- THEN it MUST also emit bounded human escalation evidence explaining that the requested inline comment could not be anchored
- AND it MUST NOT infer provider-specific positions.
