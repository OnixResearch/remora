# forge-integration Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Provider adapters SHALL report neutral review comment publication channels [r[forge-integration.review-comment-channel-evidence]]

Provider adapters SHALL return neutral review comment publication channel evidence from review comment publication without inferring channel from provider response URLs. Ranged inline anchors MUST be mapped only by providers with an explicit ranged inline endpoint contract; unsupported providers MUST use issue-thread fallback instead of fabricating ranges.

#### Scenario: Provider reports selected inline channel [r[forge-integration.review-comment-channel-evidence.scenario.inline-channel]]

- GIVEN an adapter selects a true inline review-comment endpoint from explicit validated anchor metadata and provider capability
- WHEN the provider returns a successful bounded response
- THEN the returned review comment result SHALL use the neutral `inline` channel

#### Scenario: Provider reports selected fallback channel [r[forge-integration.review-comment-channel-evidence.scenario.fallback-channel]]

- GIVEN an adapter selects an issue-thread fallback endpoint because no true inline endpoint is selected
- WHEN the provider returns a successful bounded response
- THEN the returned review comment result SHALL use the neutral `issue-thread` channel

#### Scenario: Provider maps ranged inline metadata only with explicit support [r[forge-integration.review-comment-channel-evidence.scenario.ranged-inline-support]]

- GIVEN a review comment has explicit range-start inline anchor metadata
- WHEN the selected provider supports ranged inline review comments
- THEN the adapter MUST include the range-start metadata in the provider inline request and report the `inline` channel
- WHEN the selected provider lacks verified ranged inline support
- THEN the adapter MUST publish through issue-thread fallback and report the `issue-thread` channel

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

The shell MUST support a Forgejo/Gitea-compatible adapter that maps neutral `ChangeRequestDraft`, review input retrieval, review comment, review summary values, bounded commit status retrieval, open change request discovery, and explicit inline review anchors into bounded provider API calls while keeping `changebot-core` forge-neutral. Diff parsing MUST record bounded right-side inline anchors for additions and unchanged context lines plus bounded left-side anchors for deletion lines with explicit old-position semantics.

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

#### Scenario: Anchored inline review comment [r[forge-integration.forgejo-change-request-adapter.scenario.inline-review-comment]]

- GIVEN the Forgejo/Gitea adapter declares inline review comment support
- AND a review comment draft has neutral inline anchor metadata containing commit id, file path, one-based line, and side
- WHEN the shell publishes the review comment
- THEN it MUST target the pull review endpoint with explicit path, commit id, body, and exactly one old or new position field
- AND it MUST preserve token redaction and bounded response validation

#### Scenario: Inline review fallback stays safe [r[forge-integration.forgejo-change-request-adapter.scenario.inline-review-fallback]]

- GIVEN the Forgejo/Gitea adapter lacks inline review comment support or the comment lacks anchor metadata
- WHEN the shell publishes the review comment
- THEN it MUST use the bounded issue-thread fallback or fail closed if comments are disabled
- AND it MUST NOT fabricate provider line positions

#### Scenario: Fetch pull request status failures [r[forge-integration.forgejo-change-request-adapter.scenario.fetch-status-failures]]

- GIVEN an explicitly configured Forgejo or Gitea provider and a pull request head commit SHA from provider metadata
- WHEN review input is fetched for that change request
- THEN the adapter MUST retrieve statuses for the head commit using a bounded provider request
- AND it MUST include only failed/error statuses as bounded neutral check failure observations
- AND it MUST fail closed when the status response or mapped failure count exceeds configured bounds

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

The shell MUST support a GitHub adapter that maps neutral `ChangeRequestDraft`, review input retrieval, review comment, review summary values, bounded check-run retrieval, bounded open pull request discovery, and neutral inline review anchors to bounded GitHub API requests and maps GitHub responses back to neutral result values without exposing GitHub-specific names to `changebot-core`. GitHub diff parsing MUST record bounded right-side inline anchors for additions and unchanged context lines plus bounded left-side anchors for deletion lines with explicit `LEFT` side semantics. GitHub inline review publication MUST use explicit commit id, path, one-based line, side, and bounded body from the neutral anchor; ranged anchors MUST include explicit `start_line` and `start_side` when present; unanchored comments MUST stay on the issue-thread fallback.

#### Scenario: Fetch pull request check failures [r[forge-integration.github-change-request-adapter.scenario.fetch-check-failures]]
- GIVEN an explicitly configured GitHub provider and a pull request head commit SHA from provider metadata
- WHEN review input is fetched for that pull request
- THEN the adapter MUST retrieve check runs for the head commit using a bounded provider request
- AND it MUST include only non-success check runs as bounded neutral check failure observations
- AND it MUST fail closed when the check-run response or mapped failure count exceeds configured bounds

#### Scenario: GitHub inline anchor maps to pull review comment [r[forge-integration.github-change-request-adapter.scenario.inline-anchor-comment]]

- GIVEN a review comment with a neutral inline anchor containing commit id, file path, line, and side
- WHEN the GitHub adapter builds the provider request
- THEN it MUST target the pull request review comments endpoint
- AND the request body MUST include the explicit commit id, path, line, side, and bounded body
- AND ranged anchors MUST include explicit start-line and start-side fields in the request body

### Requirement: Provider Open Change Request Discovery [r[forge-integration.provider-open-change-request-discovery]]

Provider adapters MUST support optional bounded discovery of open change request ids for scheduled review without exposing provider-specific API details to the deterministic core.

#### Scenario: GitHub open pull request discovery [r[forge-integration.provider-open-change-request-discovery.scenario.github]]

- GIVEN a GitHub scheduled repository with an explicit base branch and discovery limit
- WHEN discovery executes
- THEN the shell adapter MUST request one bounded page of open pull requests for that base branch and parse only bounded neutral change request ids

#### Scenario: Forgejo or Gitea open pull request discovery [r[forge-integration.provider-open-change-request-discovery.scenario.forgejo-gitea]]

- GIVEN a Forgejo or Gitea scheduled repository with an explicit base branch and discovery limit
- WHEN discovery executes
- THEN the shell adapter MUST request one bounded page of open pull requests for that base branch and parse only bounded neutral change request ids

#### Scenario: Oversized provider discovery response fails closed [r[forge-integration.provider-open-change-request-discovery.scenario.oversized]]

- GIVEN a provider returns more ids than the configured discovery limit or operator queue bound
- WHEN the response is parsed
- THEN the adapter MUST fail closed before schedule expansion

### Requirement: Local Git Repository Adapter [r[local-git-repository-adapter]]
The system MUST support repositories that are not attached to a forge by modeling local or remote Git-only capabilities separately from provider-backed change request capabilities.

#### Scenario: Git-only repository can produce reviewable artifacts [r[local-git-repository-adapter.scenario.reviewable-artifacts]]
- GIVEN a configured Git-only repository with no forge provider
- WHEN Changebot prepares an update or review run
- THEN it MUST produce branch, commit, diff, check, and draft artifacts without attempting provider discovery, provider credentials, or provider publication

#### Scenario: Optional push evidence is explicit [r[local-git-repository-adapter.scenario.push-explicit]]
- GIVEN a Git-only repository has a configured remote
- WHEN Changebot is asked to push a prepared branch
- THEN it MUST require explicit push policy, remote name, expected ref namespace, and post-push ref verification before recording pushed-ref evidence

#### Scenario: Missing forge capabilities fail closed with actionable status [r[local-git-repository-adapter.scenario.no-forge-status]]
- GIVEN a workflow requests change request publication for a Git-only repository
- WHEN no forge adapter is configured
- THEN Changebot MUST block publication with a stable missing-forge-capability code while preserving local artifacts for manual review

### Requirement: Disposable Forge Dogfood Lane [r[disposable-forge-dogfood-lane]]
The system MUST provide an opt-in dogfood lane that exercises a disposable forge repository from prepared change evidence through guarded publication without relying on production repositories.

#### Scenario: Dry-run disposable forge lane is token-free [r[disposable-forge-dogfood-lane.scenario.dry-run-token-free]]
- GIVEN a disposable forge lane configuration with dry-run mode enabled
- WHEN the operator runs the lane
- THEN Changebot MUST validate repository, branch, pushed-ref, check, and publication-readiness evidence without reading provider credentials or performing provider mutation calls

#### Scenario: Execute mode is guarded by explicit disposable target evidence [r[disposable-forge-dogfood-lane.scenario.execute-guarded]]
- GIVEN execute mode is requested for a disposable forge lane
- WHEN Changebot prepares to call a provider adapter
- THEN Changebot MUST require explicit disposable target markers, pushed-ref evidence, clean worktree evidence, bounded check evidence, and an allowlisted provider base URL before any provider mutation

#### Scenario: Lane writes operator receipts [r[disposable-forge-dogfood-lane.scenario.operator-receipts]]
- GIVEN a disposable forge lane completes, fails, or blocks before execution
- WHEN Changebot writes lane artifacts
- THEN it MUST emit bounded JSON receipts for input config, git preparation, pushed refs, checks, provider-readiness, publication result or block reason, and final operator status

### Requirement: Native Provider Families [r[forge-integration.native-provider-families]]

Changebot MUST natively support both HTTP API forge providers and Aspen forge providers through the same neutral shell boundary while keeping Git transport evidence separate from provider-native ChangeRequest publication evidence.

#### Scenario: HTTP provider remains native [r[forge-integration.native-provider-families.scenario.http-native]]

- GIVEN a repository configured for GitHub, Forgejo, or Gitea provider publication
- WHEN Changebot validates config, pushed-ref evidence, publication readiness, review retrieval, or review publication
- THEN it MUST use the provider's native HTTP API adapter without requiring Aspen-specific mapping evidence
- AND it MUST report neutral ChangeRequest, review, status, and publication results

#### Scenario: Aspen provider is native [r[forge-integration.native-provider-families.scenario.aspen-native]]

- GIVEN a repository configured for Aspen forge provider publication
- WHEN Changebot validates config, pushed-ref evidence, publication readiness, review retrieval, or review publication
- THEN it MUST use Aspen-native forge operations rather than HTTP pull-request endpoints
- AND it MUST report neutral ChangeRequest, review, status, and publication results

#### Scenario: Git transport is not provider publication [r[forge-integration.native-provider-families.scenario.transport-separated]]

- GIVEN a repository uses `git-remote-aspen`, SSH, HTTPS, local, or bare Git transport for branch push evidence
- WHEN Changebot records pushed-ref evidence
- THEN it MUST preserve transport evidence separately from provider-family publication evidence
- AND it MUST NOT infer that an Aspen transport implies Aspen Patch publication unless provider config explicitly selects Aspen forge

### Requirement: Aspen Native Provider Adapter [r[forge-integration.aspen-native-provider-adapter]]

The shell MUST provide an Aspen provider adapter that maps neutral ChangeRequest draft publication to Aspen Patch COB creation with explicit repository identity, base/head object identity mapping evidence, bounded request fields, and neutral result handles.

#### Scenario: Draft ChangeRequest maps to Aspen Patch COB [r[forge-integration.aspen-native-provider-adapter.scenario.create-patch]]

- GIVEN a prepared neutral ChangeRequest draft with title, body, base branch, head branch, pushed-ref evidence, and clean/check evidence
- AND Aspen provider config supplies an Aspen repository id and bounded provider endpoint or local command seam
- AND mapping evidence links the draft base and head Git SHA-1 commit ids to Aspen BLAKE3 commit ids for the same repository
- WHEN Changebot publishes through the Aspen adapter
- THEN it MUST create an Aspen Patch COB with the neutral title/body and mapped base/head BLAKE3 commit ids
- AND it MUST return a neutral `ChangeRequestResult` containing the Aspen patch id and a bounded Aspen-native handle

#### Scenario: Missing object mapping fails closed [r[forge-integration.aspen-native-provider-adapter.scenario.missing-mapping]]

- GIVEN an Aspen provider publication request has Git SHA-1 commit evidence but no matching BLAKE3 mapping evidence for base or head
- WHEN Changebot validates Aspen publication readiness
- THEN it MUST fail closed before any Aspen mutation
- AND it MUST emit a stable diagnostic naming the missing mapping field without attempting to derive or guess the BLAKE3 id

#### Scenario: Aspen adapter is optional at build and config time [r[forge-integration.aspen-native-provider-adapter.scenario.optional]]

- GIVEN Changebot is built or configured without Aspen provider support
- WHEN an operator selects Aspen provider publication
- THEN Changebot MUST fail closed with an explicit unsupported-provider diagnostic
- AND HTTP provider and Git-only workflows MUST continue to operate normally

### Requirement: Native Provider Capability Matrix [r[forge-integration.native-provider-capability-matrix]]

Provider capability negotiation MUST account for native provider family differences, including HTTP draft change requests, Aspen Patch COB creation, provider-native review/comment/status operations, and Git-only patch artifact publication.

#### Scenario: Capability matrix is provider-family explicit [r[forge-integration.native-provider-capability-matrix.scenario.explicit-matrix]]

- GIVEN operator policy requires draft ChangeRequest publication, review comments, review submission, status/check ingestion, or discovery
- WHEN Changebot validates the selected provider family
- THEN it MUST compare the policy against the selected provider's explicit capability matrix
- AND it MUST produce stable capability mismatch diagnostics for unsupported native operations

#### Scenario: Provider-native result handles stay neutral [r[forge-integration.native-provider-capability-matrix.scenario.neutral-handles]]

- GIVEN an HTTP provider returns an HTTP URL or Aspen returns an Aspen patch handle
- WHEN Changebot records publication or review results
- THEN it MUST expose bounded neutral result fields plus provider-family metadata
- AND deterministic core planning MUST NOT branch on provider-specific handle syntax

### Requirement: Aspen Patch dry-run command [r[aspen-patch-dry-run-command]]

Changebot MUST provide a token-free operator command that validates native Aspen Patch publication input and records the generated Patch request without mutating an Aspen forge.

#### Scenario: Valid Aspen mapping records request [r[aspen-patch-dry-run-command.scenario.valid-mapping]]

- GIVEN an Aspen repository, draft ChangeRequest, and explicit Git SHA-1 to Aspen BLAKE3 mapping evidence for the same repository
- WHEN the operator runs the Aspen Patch dry-run command
- THEN Changebot writes bounded request and result artifacts with a draft Aspen Patch handle
- AND no credential value or provider mutation is required

#### Scenario: Invalid mapping fails closed [r[aspen-patch-dry-run-command.scenario.invalid-mapping]]

- GIVEN an Aspen Patch dry-run input whose mapping source does not match the Git SHA-1 publication evidence
- WHEN the operator runs the Aspen Patch dry-run command
- THEN Changebot rejects the input before recording a successful Patch request

### Requirement: Aspen Patch execute command

Changebot MUST provide an explicit execute command for native Aspen Patch publication that validates the same Aspen mapping evidence as dry-run mode, invokes an operator-supplied local publisher command, and records bounded request/result artifacts only after the publisher returns a valid Aspen Patch response.

#### Scenario: Command publisher creates patch

- GIVEN an Aspen repository, draft ChangeRequest, explicit Git SHA-1 to Aspen BLAKE3 mapping evidence, and an operator-supplied publisher command
- WHEN the operator runs the Aspen Patch execute command
- THEN Changebot MUST send the validated Aspen Patch creation request as JSON to the command stdin
- AND it MUST parse bounded JSON stdout into a neutral ChangeRequest result containing the Aspen patch id and handle
- AND it MUST write request and result artifacts for operator evidence

#### Scenario: Publisher failure fails closed

- GIVEN the publisher command exits non-zero, times out, emits malformed JSON, or emits oversized output
- WHEN the operator runs the Aspen Patch execute command
- THEN Changebot MUST fail closed without recording a successful Patch result
- AND it MUST return a bounded diagnostic naming the command failure field

### Requirement: Aspen CLI Patch Publisher Wrapper [r[aspen-cli-patch-publisher-wrapper]]

Changebot SHALL provide a local publisher wrapper that speaks the `AspenPatchCreateRequest`/`AspenPatchCreateResponse` JSON protocol and delegates Patch COB creation to Aspen's native CLI without storing or printing credentials.

#### Scenario: Wrapper invokes native Aspen patch create [r[aspen-cli-patch-publisher-wrapper.scenario.native-cli]]

- GIVEN a valid Changebot Aspen patch create request with bridge-provided Aspen BLAKE3 base and head ids
- WHEN the wrapper is run as the `aspen-patch-execute` publisher command
- THEN it SHALL invoke Aspen's native `patch create` operation with repository id, title, description, base Aspen id, and head Aspen id
- AND it SHALL emit a bounded Changebot `AspenPatchCreateResponse` JSON object on stdout.

#### Scenario: Wrapper remains secret-free in reports and tests [r[aspen-cli-patch-publisher-wrapper.scenario.secret-free]]

- GIVEN Aspen credentials are provided through operator environment or Aspen CLI configuration
- WHEN the wrapper runs or fails
- THEN it MUST NOT require credential values in command-line arguments, generated fixtures, committed docs, or CI smoke artifacts
- AND diagnostic text SHALL be redacted/truncated before being emitted to Changebot.

#### Scenario: Wrapper does not infer object mappings [r[aspen-cli-patch-publisher-wrapper.scenario.no-mapping-inference]]

- GIVEN the Changebot request includes Git SHA-1 values and corresponding Aspen BLAKE3 values
- WHEN the wrapper prepares the Aspen CLI invocation
- THEN it SHALL use the supplied Aspen BLAKE3 values for Patch COB base/head ids
- AND it MUST NOT compute or guess Git SHA-1 to Aspen BLAKE3 mappings locally.

