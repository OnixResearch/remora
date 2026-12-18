## MODIFIED Requirements

### Requirement: Review publication channel evidence [r[code-review.review-publication-channel-evidence]]

Review publication reports MUST include bounded per-comment channel details and machine-readable routing reason codes so operators can distinguish inline publication from issue-thread fallback and aggregate fallback causes without inspecting raw provider payloads.

#### Scenario: Comment fallback includes routing reason code [r[code-review.review-publication-channel-evidence.routing-code]]

- GIVEN review publication posts a review comment through issue-thread fallback
- WHEN the publication report is written
- THEN the comment detail MUST include the actual neutral channel
- AND the comment detail MUST include a bounded machine-readable routing reason code
- AND the detail MUST NOT include provider secrets, raw provider payloads, or provider-specific position payloads
