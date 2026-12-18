## ADDED Requirements

### Requirement: GitLab provider adapter [r[forge-integration.gitlab-provider-adapter]]

The shell MUST support a GitLab provider adapter that maps neutral ChangeRequest, review input, review comment, review summary, reviewer-state, status/pipeline, label, issue, and open-change-request discovery operations to bounded GitLab merge-request and issue API calls while keeping `changebot-core` forge-neutral.

#### Scenario: Merge request maps to neutral change request [r[forge-integration.gitlab-provider-adapter.scenario.merge-request-mapping]]

- GIVEN a configured GitLab project and merge request id
- WHEN the GitLab adapter fetches provider data
- THEN it MUST expose the result as the same neutral `ChangeRequest` shape used by other providers
- AND GitLab-specific field names such as project id, iid, merge request, target branch, and source branch MUST remain inside shell adapter metadata

#### Scenario: Draft change request publishes as merge request [r[forge-integration.gitlab-provider-adapter.scenario.publish-merge-request]]

- GIVEN a neutral ChangeRequest draft with pushed-ref evidence, title, body, base branch, and head branch
- AND GitLab provider publication is explicitly enabled
- WHEN Changebot publishes through the GitLab adapter
- THEN the adapter MUST create or update a GitLab merge request using bounded provider requests
- AND it MUST return a neutral ChangeRequest result with provider id, iid when available, URL, and provider-family metadata
- AND it MUST fail closed before token lookup or provider calls for missing pushed-ref evidence, repository mismatch, unsupported draft settings, malformed response, or over-limit response

#### Scenario: GitLab review input includes diff anchors and pipelines [r[forge-integration.gitlab-provider-adapter.scenario.review-input]]

- GIVEN an explicitly configured GitLab provider and merge request reference
- WHEN review input is fetched
- THEN the adapter MUST retrieve bounded diff metadata, head commit identity, inline anchor observations where supported, and failed pipeline/job/status observations
- AND it MUST normalize them to Changebot review input without exposing raw provider payloads or credentials

#### Scenario: GitLab inline review comment uses explicit anchors [r[forge-integration.gitlab-provider-adapter.scenario.inline-comment]]

- GIVEN the GitLab adapter declares inline discussion support
- AND a review comment draft has neutral inline anchor metadata containing commit id, file path, one-based line, side, and optional range metadata
- WHEN the shell publishes the review comment
- THEN it MUST use GitLab's merge-request discussion or review-comment API with explicit provider mapping from the neutral anchor
- AND it MUST fall back or fail closed when the anchor cannot be mapped without fabricating provider positions

#### Scenario: GitLab open merge request discovery is bounded [r[forge-integration.gitlab-provider-adapter.scenario.discovery]]

- GIVEN a GitLab scheduled repository with explicit project identity, target branch, and discovery limit
- WHEN provider open-change-request discovery executes
- THEN the adapter MUST request a bounded page of open merge requests and lower only bounded neutral change request ids into the schedule queue
- AND oversized, paginated-beyond-limit, or malformed discovery responses MUST fail closed before schedule expansion

### Requirement: Provider reviewer-state capability [r[forge-integration.reviewer-state-capability]]

Provider adapters MUST declare whether they can submit request-changes, approve, comment-only, resolve-thread, reopen-thread, and status-check review states. Changebot MUST map pre-merge lifecycle effects only through declared capabilities and provider-specific safe fallbacks.

#### Scenario: Provider supports request changes [r[forge-integration.reviewer-state-capability.scenario.request-changes-supported]]

- GIVEN a neutral request-changes review-state effect
- AND the selected provider declares native request-changes support
- WHEN the adapter publishes the state
- THEN it MUST use the native provider review-state endpoint and return bounded neutral state evidence

#### Scenario: Provider lacks approval support [r[forge-integration.reviewer-state-capability.scenario.approval-unsupported]]

- GIVEN a neutral approve effect
- AND the selected provider lacks approval support or the configured token lacks permission
- WHEN publication is attempted
- THEN Changebot MUST fail closed or use an explicitly configured comment-only fallback
- AND the result MUST not claim provider approval occurred

### Requirement: Provider issue capability [r[forge-integration.issue-capability]]

Provider adapters MUST declare issue creation, issue update, label, assignee, duplicate search, and issue-comment capabilities separately from change-request capabilities.

#### Scenario: Issue draft publishes only with explicit support [r[forge-integration.issue-capability.scenario.issue-publication]]

- GIVEN a neutral issue draft and provider issue publication enabled
- WHEN Changebot validates publication readiness
- THEN it MUST require provider issue capability, repository identity, credential source, label/assignee support when requested, and duplicate policy
- AND it MUST fail closed before provider calls when any required issue capability is missing

### Requirement: Product-surface webhook ingestion [r[forge-integration.product-surface-webhook-ingestion]]

Provider webhook ingestion for review interactions MUST validate event authenticity, provider identity, repository identity, actor authorization, event type, body bounds, and replay/idempotency keys before lowering provider payloads into neutral interaction events.

#### Scenario: Duplicate webhook is idempotent [r[forge-integration.product-surface-webhook-ingestion.scenario.idempotent]]

- GIVEN the same provider webhook delivery id or event digest is received more than once
- WHEN Changebot lowers webhook input into interaction events
- THEN it MUST produce at most one accepted neutral interaction event for that id within the configured retention window
- AND duplicate receipts MUST be reported without publishing duplicate replies

#### Scenario: Invalid webhook fails before reasoning [r[forge-integration.product-surface-webhook-ingestion.scenario.invalid-fails-before-reasoning]]

- GIVEN a webhook payload has invalid signature, unsupported provider kind, missing repository identity, unauthorized actor, malformed JSON, or over-limit body
- WHEN webhook ingestion runs
- THEN Changebot MUST reject it before provider mutation, reasoning execution, or state transition
- AND it MUST write a bounded diagnostic artifact when an explicit state/output path is configured
