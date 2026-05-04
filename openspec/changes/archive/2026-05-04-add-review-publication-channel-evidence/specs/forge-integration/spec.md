## MODIFIED Requirements

### Requirement: Provider adapters SHALL report neutral review comment publication channels

Provider adapters SHALL return neutral review comment publication channel evidence from review comment publication without inferring channel from provider response URLs.

#### Scenario: Provider reports selected inline channel

- GIVEN an adapter selects a true inline review-comment endpoint from explicit validated anchor metadata and provider capability
- WHEN the provider returns a successful bounded response
- THEN the returned review comment result SHALL use the neutral `inline` channel.

#### Scenario: Provider reports selected fallback channel

- GIVEN an adapter selects an issue-thread fallback endpoint because no true inline endpoint is selected
- WHEN the provider returns a successful bounded response
- THEN the returned review comment result SHALL use the neutral `issue-thread` channel.
