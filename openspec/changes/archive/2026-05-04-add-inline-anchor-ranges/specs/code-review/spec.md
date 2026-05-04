## MODIFIED Requirements

### Requirement: Inline review anchor metadata [r[code-review.inline-review-anchor-metadata]]

Review planning MUST attach inline review comments only to explicit bounded anchors observed in the diff metadata, and anchors MAY include optional range-start metadata when the observed diff and finding line range establish a deterministic same-file range.

#### Scenario: Multi-line finding preserves range-start metadata [r[code-review.inline-review-anchor-metadata.scenario.ranged-anchor]]

- GIVEN a deterministic finding with a multi-line range and matching observed terminal inline anchor metadata
- WHEN review planning creates a review comment draft
- THEN the draft MUST include the terminal anchor line and MAY include explicit start-line metadata for provider adapters that support ranged comments
