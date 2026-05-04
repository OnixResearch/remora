## MODIFIED Requirements

### Requirement: Review Input Fetching [r[code-review.review-input-fetching]]
The shell MUST fetch bounded change request metadata, diffs, inline anchor metadata, and check/status observations from supported provider adapters before constructing neutral `CodeReviewInput` values for deterministic planning.

#### Scenario: Forgejo/Gitea diff anchors are explicit [r[code-review.review-input-fetching.scenario.forgejo-inline-anchors]]
- GIVEN a Forgejo/Gitea review input fetch has a bounded diff and explicit head commit SHA
- WHEN the shell parses added diff lines
- THEN it MUST attach bounded right-side inline anchors with the head commit id, file path, one-based line, and side metadata
- AND it MUST fail closed when anchor counts exceed configured review comment bounds.
