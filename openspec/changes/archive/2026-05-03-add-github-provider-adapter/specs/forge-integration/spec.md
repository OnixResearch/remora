## ADDED Requirements

### Requirement: GitHub ChangeRequest Adapter [r[forge-integration.github-change-request-adapter]]

The shell MUST support a GitHub adapter that maps neutral `ChangeRequestDraft`, review input retrieval, review comment, and review summary values to bounded GitHub API requests and maps GitHub responses back to neutral result values without exposing GitHub-specific names to `changebot-core`.

#### Scenario: Draft ChangeRequest maps to GitHub request [r[forge-integration.github-change-request-adapter.scenario.maps-draft]]

- GIVEN a neutral draft ChangeRequest with title, body, prepared head branch, and configured base branch
- WHEN the GitHub adapter publishes it
- THEN the adapter MUST send a bounded authenticated request to the configured repository pull request route
- AND the returned provider id and URL MUST be exposed as a neutral `ChangeRequestResult`

#### Scenario: Review retrieval maps to neutral input [r[forge-integration.github-change-request-adapter.scenario.review-retrieval]]

- GIVEN an explicit GitHub provider configuration and ChangeRequest id
- WHEN the shell fetches review input
- THEN it MUST retrieve bounded provider metadata and diff responses
- AND it MUST construct a neutral `CodeReviewInput` with GitHub confined to the repository forge kind

#### Scenario: Provider safety remains explicit [r[forge-integration.github-change-request-adapter.scenario.fail-closed]]

- GIVEN GitHub publication or review execution is requested
- WHEN provider config, repository identity, credentials, capabilities, pushed-ref evidence, response shape, or response bounds are invalid
- THEN the shell MUST fail closed before publishing fallback artifacts or silently switching providers
