## ADDED Requirements

### Requirement: Review fetch inline anchor coverage evidence [r[code-review.review-fetch-inline-anchor-coverage]]

Review fetch and provider-backed review orchestration MUST persist bounded inline-anchor coverage evidence derived from fetched `CodeReviewInput` so operators can audit observed inline-anchor availability without scanning raw diffs.

#### Scenario: Review fetch writes coverage artifact [r[code-review.review-fetch-inline-anchor-coverage.scenario.fetch-artifact]]

- GIVEN review-fetch writes a fetched review input artifact
- WHEN the input contains bounded inline anchors
- THEN the command MUST write an inline-anchor coverage artifact with total, left-side, right-side, and per-file counts
- AND the CLI report MUST include the coverage artifact path

#### Scenario: Review orchestration records provider fetch coverage [r[code-review.review-fetch-inline-anchor-coverage.scenario.orchestration-artifact]]

- GIVEN review-orchestrate fetches provider input by change request id
- WHEN it persists `review-input.json`
- THEN it MUST also persist a bounded inline-anchor coverage artifact and include it in orchestration stages

#### Scenario: Coverage is neutral evidence [r[code-review.review-fetch-inline-anchor-coverage.scenario.neutral-evidence]]

- GIVEN provider-specific review input retrieval produced anchors
- WHEN coverage evidence is written
- THEN it MUST expose neutral counts and file paths only
- AND it MUST NOT include provider credentials, raw tokens, or provider-specific position payloads
