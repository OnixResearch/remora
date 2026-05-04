## MODIFIED Requirements

### Requirement: Review findings and comments [r[code-review.findings-comments]]
Review output MUST distinguish deterministic findings, Hermes-assisted findings, human escalation notes, and forge publication effects. Comments MUST reference neutral file paths and line ranges without provider-specific position IDs in core. When observed diff metadata contains explicit inline anchors for additions or unchanged context lines, core MAY attach bounded neutral inline anchor metadata to review comment drafts; it MUST NOT fabricate anchors for deletion-only or unobserved lines.

#### Scenario: Matching inline anchor is attached [r[code-review.findings-comments.scenario.inline-anchor-attached]]
- GIVEN a deterministic finding with a file path and one-based line range
- AND the observed diff includes an explicit matching inline anchor for the terminal line, including an addition or unchanged context line
- WHEN review effects are planned
- THEN the resulting review comment MUST include the neutral inline anchor metadata
- AND the metadata MUST preserve any verified range-start metadata when both start and terminal anchors are observed
