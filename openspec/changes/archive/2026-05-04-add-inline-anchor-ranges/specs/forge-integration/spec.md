## MODIFIED Requirements

### Requirement: Provider review publication channel evidence [r[forge-integration.provider-review-publication-channel-evidence]]

Provider adapters MUST report whether each review comment was sent through an inline or issue-thread publication channel, and ranged inline anchors MUST be mapped only by providers with an explicit ranged inline endpoint contract.

#### Scenario: Ranged anchors use provider support or fallback [r[forge-integration.provider-review-publication-channel-evidence.scenario.ranged-anchor-support]]

- GIVEN a review comment with explicit ranged inline anchor metadata
- WHEN a provider adapter supports ranged inline review comments
- THEN the adapter MUST map the range metadata into the provider request and report the inline channel
- WHEN a provider adapter lacks verified ranged inline support
- THEN the adapter MUST use the issue-thread fallback and report the issue-thread channel
