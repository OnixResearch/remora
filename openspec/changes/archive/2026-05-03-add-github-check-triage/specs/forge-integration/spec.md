## MODIFIED Requirements

### Requirement: GitHub ChangeRequest Adapter [r[forge-integration.github-change-request-adapter]]

The shell MUST support a GitHub adapter that maps neutral `ChangeRequestDraft`, review input retrieval, review comment, review summary values, and bounded check-run retrieval to bounded GitHub API requests and maps GitHub responses back to neutral result values without exposing GitHub-specific names to `changebot-core`.

#### Scenario: Fetch pull request check failures [r[forge-integration.github-change-request-adapter.scenario.fetch-check-failures]]
- GIVEN an explicitly configured GitHub provider and a pull request head commit SHA from provider metadata
- WHEN review input is fetched for that pull request
- THEN the adapter MUST retrieve check runs for the head commit using a bounded provider request
- AND it MUST include only non-success check runs as bounded neutral check failure observations
- AND it MUST fail closed when the check-run response or mapped failure count exceeds configured bounds
