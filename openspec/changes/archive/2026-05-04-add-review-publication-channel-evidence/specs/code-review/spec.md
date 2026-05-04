## MODIFIED Requirements

### Requirement: Review publication reports SHALL expose comment channel evidence

Review publication reports SHALL include bounded per-comment details that identify whether each posted review comment used a true inline review-comment channel or an issue-thread fallback channel.

#### Scenario: Inline comment report detail

- GIVEN a review comment effect with validated inline anchor metadata
- AND the selected provider publishes the comment through a true inline review-comment endpoint
- WHEN Changebot writes the review publication report
- THEN the matching comment detail SHALL report `channel = "inline"`
- AND the report SHALL include the provider result id and URL
- AND existing posted comment counts and URL lists SHALL remain present.

#### Scenario: Fallback comment report detail

- GIVEN a review comment effect without usable inline publication metadata or provider inline support
- WHEN Changebot publishes the comment through the issue-thread fallback path
- THEN the matching comment detail SHALL report `channel = "issue-thread"`
- AND the report SHALL include the provider result id and URL.
