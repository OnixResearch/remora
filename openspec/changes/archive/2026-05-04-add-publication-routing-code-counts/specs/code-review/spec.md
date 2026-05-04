## MODIFIED Requirements

### Requirement: Review Publication Channel Evidence [r[code-review.review-publication-channel-evidence]]

Review publication reports SHALL include bounded per-comment details that identify whether each posted review comment used a true inline review-comment channel or an issue-thread fallback channel, plus a stable machine-readable routing reason code and aggregate counts for those routing reason codes.

#### Scenario: Inline publication reported [r[code-review.review-publication-channel-evidence.inline]]

- GIVEN a review comment with valid inline anchor metadata
- WHEN provider publication posts it through an inline review-comment endpoint
- THEN the matching comment detail SHALL report `channel = "inline"`
- AND the matching comment detail SHALL include a stable routing reason code for inline publication
- AND the aggregate routing-code counts SHALL include the inline routing code
- AND the report SHALL include the provider result id and URL

#### Scenario: Issue-thread fallback reported [r[code-review.review-publication-channel-evidence.issue-thread]]

- GIVEN a review comment without usable inline anchor metadata or provider inline support
- WHEN provider publication posts it through an issue-thread or summary fallback channel
- THEN the matching comment detail SHALL report `channel = "issue-thread"`
- AND the matching comment detail SHALL include a bounded machine-readable routing reason code
- AND the aggregate routing-code counts SHALL include that fallback routing code
- AND the report SHALL include the provider result id and URL
