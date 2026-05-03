# forge-integration Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Forge-Neutral Model [r[forge-integration.neutral-model]]

Core types MUST model repositories, branches, commits, diffs, reviews, comments, labels, statuses, and change requests with forge-neutral names and capability flags. Forge-specific names SHALL be confined to adapter mapping layers.

#### Scenario: GitHub pull request maps to neutral change request [r[forge-integration.neutral-model.scenario.github-mapping]]

- GIVEN a GitHub pull request returned by the GitHub adapter
- WHEN the adapter exposes it to core-facing code
- THEN it is represented as a neutral `ChangeRequest`
- AND GitHub-specific fields are either mapped to neutral capabilities or stored as adapter metadata

#### Scenario: GitLab merge request maps to same neutral type [r[forge-integration.neutral-model.scenario.gitlab-mapping]]

- GIVEN a GitLab merge request returned by the GitLab adapter
- WHEN the adapter exposes it to core-facing code
- THEN it is represented as the same neutral `ChangeRequest` shape used for GitHub
- AND planning logic does not branch on GitLab-specific terminology

### Requirement: Multiple Forge Adapters [r[forge-integration.multiple-adapters]]

The shell SHALL support replaceable forge adapters and MUST NOT require GitHub to be present for repositories hosted on GitLab, Forgejo/Gitea, or plain Git remotes.

#### Scenario: Forgejo repository update [r[forge-integration.multiple-adapters.scenario.forgejo-update]]

- GIVEN repository configuration selects a Forgejo-compatible adapter
- WHEN an update plan requests a change request
- THEN the shell uses the Forgejo/Gitea API mapping
- AND no GitHub API concepts are required by the core plan

#### Scenario: Patch-only workflow [r[forge-integration.multiple-adapters.scenario.patch-only]]

- GIVEN repository configuration selects patch-only mode
- WHEN an update plan is ready for publication
- THEN the shell produces a patch series or branch artifact
- AND the core still records the publication as a neutral change request outcome

### Requirement: Capability Negotiation [r[forge-integration.capability-negotiation]]

Adapters MUST declare supported capabilities such as draft change requests, labels, reviewers, assignees, status checks, inline review comments, review submission, comment resolution, branch protection discovery, and auto-merge.

#### Scenario: Unsupported capability is rejected [r[forge-integration.capability-negotiation.scenario.unsupported-capability]]

- GIVEN policy requires draft change requests
- AND the selected adapter does not support drafts
- WHEN the core validates adapter capabilities against policy
- THEN it returns a structured capability mismatch
- AND the shell does not publish a non-draft change request silently

#### Scenario: Inline review comments fall back safely [r[forge-integration.capability-negotiation.scenario.inline-review-fallback]]

- GIVEN policy allows automated code review
- AND the selected adapter does not support inline review comments
- WHEN a review plan contains file-and-line findings
- THEN the plan uses summary-only publication or human escalation
- AND the shell does not assume GitHub-style review APIs exist

### Requirement: Forgejo ChangeRequest Adapter [r[forge-integration.forgejo-change-request-adapter]]

The shell MUST support a Forgejo/Gitea-compatible adapter that maps neutral `ChangeRequestDraft`, review comment, and review summary values to provider API requests and maps provider responses back to neutral result values without exposing provider-specific names to `changebot-core`.

#### Scenario: Draft ChangeRequest maps to provider request [r[forge-integration.forgejo-change-request-adapter.scenario.maps-draft]]

- GIVEN a neutral draft ChangeRequest with title, body, prepared head branch, and configured base branch
- WHEN the Forgejo/Gitea adapter publishes it
- THEN the adapter sends a bounded provider request with the configured repository owner/name, base branch, head branch, title, body, and draft preference when supported
- AND the returned provider id and URL are exposed as a neutral `ChangeRequestResult`

#### Scenario: Provider terminology stays in shell [r[forge-integration.forgejo-change-request-adapter.scenario.provider-terms-contained]]

- GIVEN the provider API calls the published object a pull request
- WHEN adapter code parses the provider response
- THEN provider-specific field names remain inside `changebot-std` mapping code
- AND `changebot-core` continues to use neutral ChangeRequest terminology only

#### Scenario: Provider-backed review comments [r[forge-integration.forgejo-change-request-adapter.scenario.provider-review-comments]]

- GIVEN a configured Forgejo or Gitea adapter with comment publication capability
- WHEN the shell publishes a neutral review comment or review summary
- THEN the adapter MUST send a bounded authenticated provider request only after config, repository, capability, credential source, and draft validation pass
- AND it MUST parse a bounded provider response into neutral `ReviewCommentResult` or `ReviewSubmissionResult` evidence
- AND it MUST fail closed before provider calls for unsupported capabilities, repository mismatches, missing credentials, malformed drafts, malformed responses, or oversized responses

#### Scenario: Inline review metadata remains explicit [r[forge-integration.forgejo-change-request-adapter.scenario.inline-review-metadata-explicit]]

- GIVEN a neutral review draft without provider-specific commit or diff-position metadata
- WHEN the Forgejo or Gitea adapter publishes review feedback
- THEN it MUST NOT pretend to create provider inline review threads requiring unavailable metadata
- AND it MUST either publish bounded comment-thread feedback with file and line context or fail closed when the configured capability does not permit comments

### Requirement: Provider Publication Safety [r[forge-integration.provider-publication-safety]]

The shell MUST fail closed before real forge publication unless an explicit provider adapter, repository identity, base/head branches, credentials, capability policy, and verified execution evidence are present.

#### Scenario: Explicit enablement is required [r[forge-integration.provider-publication-safety.scenario.explicit-enablement]]

- GIVEN a prepared ChangeRequest draft and no explicit Forgejo/Gitea publication configuration
- WHEN the operator requests non-dry-run publication
- THEN the CLI returns a structured policy error
- AND no provider HTTP request is attempted

#### Scenario: Secrets are redacted from evidence [r[forge-integration.provider-publication-safety.scenario.secret-redaction]]

- GIVEN a provider token is used for publication
- WHEN the adapter records request, response, or error evidence
- THEN authorization headers and token values are omitted or redacted
- AND bounded evidence still identifies provider kind, route, status, and neutral ChangeRequest result when available

#### Scenario: Provider errors are bounded [r[forge-integration.provider-publication-safety.scenario.bounded-provider-error]]

- GIVEN the provider returns a non-success status with a large response body
- WHEN publication fails
- THEN the shell records a bounded error excerpt and status code
- AND it does not retry indefinitely or publish a fallback artifact silently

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
