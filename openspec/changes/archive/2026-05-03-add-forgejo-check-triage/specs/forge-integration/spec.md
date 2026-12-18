## MODIFIED Requirements

### Requirement: Forgejo ChangeRequest Adapter [r[forge-integration.forgejo-change-request-adapter]]
The shell MUST support a Forgejo/Gitea-compatible adapter that maps neutral `ChangeRequestDraft`, review input retrieval, review comment, review summary values, and bounded commit status retrieval to provider API requests and maps provider responses back to neutral result values without exposing provider-specific names to `changebot-core`.

#### Scenario: Provider-backed review comments [r[forge-integration.forgejo-change-request-adapter.scenario.provider-review-comments]]
- GIVEN a configured Forgejo or Gitea adapter with comment publication capability
- WHEN the shell publishes a neutral review comment or review summary
- THEN the adapter MUST send a bounded authenticated provider request only after config, repository, capability, credential source, and draft validation pass
- AND it MUST parse a bounded provider response into neutral `ReviewCommentResult` or `ReviewSubmissionResult` evidence
- AND it MUST fail closed before provider calls for unsupported capabilities, repository mismatches, missing credentials, malformed drafts, malformed responses, or oversized responses

#### Scenario: Fetch pull request status failures [r[forge-integration.forgejo-change-request-adapter.scenario.fetch-status-failures]]
- GIVEN an explicitly configured Forgejo or Gitea provider and a pull request head commit SHA from provider metadata
- WHEN review input is fetched for that change request
- THEN the adapter MUST retrieve statuses for the head commit using a bounded provider request
- AND it MUST include only failed/error statuses as bounded neutral check failure observations
- AND it MUST fail closed when the status response or mapped failure count exceeds configured bounds
