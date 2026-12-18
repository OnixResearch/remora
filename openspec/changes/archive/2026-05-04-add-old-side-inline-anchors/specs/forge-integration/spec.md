## MODIFIED Requirements

### Requirement: Review Comment Publication Channel Evidence [r[forge-integration.review-comment-channel-evidence]]
Provider adapters SHALL return neutral review comment publication channel evidence from review comment publication without inferring channel from provider response URLs. Ranged inline anchors MUST be published inline only for providers with explicit range support; single-line right-side and supported left-side anchors MUST use the provider inline endpoint when capability and validation allow it, otherwise adapters MUST report the issue-thread fallback channel.

#### Scenario: Provider publishes supported left-side inline anchor [r[forge-integration.review-comment-channel-evidence.scenario.left-inline-channel]]
- GIVEN a provider adapter with explicit left-side inline support
- AND a review comment draft carries a valid single-line left-side anchor
- WHEN the adapter publishes the review comment
- THEN it MUST call the provider inline review endpoint with old-side semantics
- AND it MUST return `inline` channel evidence
