## MODIFIED Requirements

### Requirement: Review Findings and Comments [r[code-review.findings-comments]]
Review output MUST distinguish deterministic findings, Hermes-assisted findings, human escalation notes, and forge publication effects. Comments MUST reference neutral file paths and line ranges without embedding provider-specific position encodings. When provider observations include explicit matching inline anchors for additions, unchanged context, or supported deletion-side lines, review comments MUST carry the matching neutral anchor; otherwise they MUST use summary fallback or omit inline publication rather than guessing.

#### Scenario: Matching deletion-side inline anchor is attached [r[code-review.findings-comments.scenario.left-anchor-attached]]
- GIVEN a deterministic finding with a file path and one-based line range on a deleted line
- AND the diff observation contains a matching bounded left-side inline anchor for that path and line
- WHEN review effects are planned
- THEN the review comment draft MUST carry the left-side inline anchor metadata
- AND the core MUST NOT encode provider-specific old-position fields
