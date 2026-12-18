## MODIFIED Requirements

### Requirement: Forgejo ChangeRequest Adapter [r[forge-integration.forgejo-change-request-adapter]]

The shell MUST support a Forgejo/Gitea-compatible adapter that maps neutral `ChangeRequestDraft`, review comment, and review summary values to provider API requests and maps provider responses back to neutral result values without exposing provider-specific names to `changebot-core`.

#### Scenario: Provider-backed review comments [r[forge-integration.adapter-contract.scenario.provider-review-comments]]

- GIVEN a configured Forgejo or Gitea adapter with comment publication capability
- WHEN the shell publishes a neutral review comment or review summary
- THEN the adapter MUST send a bounded authenticated provider request only after config, repository, capability, credential source, and draft validation pass
- AND it MUST parse a bounded provider response into neutral `ReviewCommentResult` or `ReviewSubmissionResult` evidence
- AND it MUST fail closed before provider calls for unsupported capabilities, repository mismatches, missing credentials, malformed drafts, malformed responses, or oversized responses

#### Scenario: Inline review metadata remains explicit [r[forge-integration.adapter-contract.scenario.inline-review-metadata-explicit]]

- GIVEN a neutral review draft without provider-specific commit or diff-position metadata
- WHEN the Forgejo or Gitea adapter publishes review feedback
- THEN it MUST NOT pretend to create provider inline review threads requiring unavailable metadata
- AND it MUST either publish bounded comment-thread feedback with file and line context or fail closed when the configured capability does not permit comments
