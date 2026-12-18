## MODIFIED Requirements

### Requirement: Code Review Workflow [r[code-review.workflow]]

The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, produces bounded review findings, and exposes shell commands for provider-backed review input retrieval, review planning, Hermes-assisted review requests, neutral dry-run publication of review effects, and explicit provider-backed review publication execution.

#### Scenario: Provider-backed review input retrieval [r[code-review.workflow.scenario.provider-review-input-retrieval]]

- GIVEN an explicit enabled Forgejo/Gitea publication config and a bounded change-request id
- WHEN the operator runs review retrieval
- THEN Changebot MUST validate config, repository identity, bounds, and request parameters before resolving credentials or calling the provider
- AND it MUST fetch provider change-request metadata and diff data through bounded shell requests
- AND it MUST map the result into neutral `CodeReviewInput` JSON for the existing review planning command
- AND it MUST fail closed for missing config, disabled publication, unsupported provider, missing credentials, malformed provider responses, oversized diffs, or bound violations
