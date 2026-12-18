## ADDED Requirements

### Requirement: Interactive review assistant [r[code-review.interactive-review-assistant]]

Changebot MUST support bounded forge-neutral interactive review conversations initiated from provider comments, explicit CLI input, or scheduled operator events. The deterministic core MUST model interaction events, command intents, selected context, planned replies, review-control state changes, and escalation outcomes as data. The shell MUST validate provider payloads and reasoning responses before any reply, state transition, or publication effect is emitted.

#### Scenario: Clarification question becomes bounded reply [r[code-review.interactive-review-assistant.scenario.clarification-reply]]

- GIVEN a provider comment mentions the configured Changebot identity and asks about an existing review finding
- AND the shell validates the provider event, actor, change request, referenced finding id, and bounded comment body
- WHEN interaction planning runs with reasoning enabled
- THEN Changebot MUST select only bounded review, diff, finding, policy, and conversation context for the reasoning request
- AND it MUST validate the typed reply before emitting a neutral `PostReviewReply` effect
- AND the reply artifact MUST cite source finding ids or state that no matching finding was available

#### Scenario: Review control command updates state [r[code-review.interactive-review-assistant.scenario.control-command]]

- GIVEN an authorized actor posts a supported review-control command such as pause, resume, resolve, rereview, or summarize
- WHEN the shell lowers the provider event into a neutral interaction command
- THEN core planning MUST update review automation state only through an explicit bounded state-transition result
- AND unsupported, unauthorized, ambiguous, or over-limit commands MUST produce a structured diagnostic without publishing provider mutations

#### Scenario: Conversation history is bounded [r[code-review.interactive-review-assistant.scenario.history-bounds]]

- GIVEN a change request has many prior comments or assistant replies
- WHEN Changebot prepares interaction context
- THEN it MUST include at most the configured number of recent or referenced interaction events
- AND it MUST preserve a truncation marker or diagnostic rather than passing unbounded conversation history to reasoning

### Requirement: Review finishing touches and autofix proposals [r[code-review.finishing-touches]]

Changebot MUST support CodeRabbit-class finishing-touch workflows, including suggested fixes, unit-test generation, docstring generation, code simplification, and merge-conflict resolution, as explicit bounded proposal artifacts. Applying a proposal MUST require guarded execution and verification evidence; reasoning output MUST NOT directly mutate source, publish patches, mark comments resolved, or approve a change request.

#### Scenario: Suggested fix is proposed before apply [r[code-review.finishing-touches.scenario.suggested-fix-proposal]]

- GIVEN a validated review finding whose remediation is eligible for generated patch suggestions
- WHEN Changebot requests or receives a proposed fix
- THEN the proposal MUST be normalized into bounded patch-series or structural-edit data with file path, hunk, rationale, confidence, and source finding ids
- AND the shell MUST write a proposal artifact before any workspace mutation
- AND malformed, oversized, binary, generated, vendored, or policy-disallowed edits MUST fail closed

#### Scenario: Unit-test or docstring generation remains guarded [r[code-review.finishing-touches.scenario.test-docstring-guarded]]

- GIVEN an operator or authorized interaction requests generated tests or docstrings
- WHEN Changebot prepares finishing-touch work
- THEN it MUST produce bounded proposal artifacts and required verification commands
- AND applying those artifacts MUST go through the same guarded apply/check/report path used for other Changebot mutations

#### Scenario: Merge-conflict resolution is advisory first [r[code-review.finishing-touches.scenario.conflict-resolution-advisory]]

- GIVEN a change request has a merge conflict observation from a provider or local Git check
- WHEN conflict-resolution assistance is requested
- THEN Changebot MAY produce a bounded conflict-resolution proposal with affected files, conflict markers, rationale, and required checks
- AND it MUST NOT force-push, rebase, resolve conflicts, or mark the provider conflict resolved without explicit guarded execution evidence

### Requirement: Review walkthrough artifact [r[code-review.review-walkthrough]]

Changebot MUST emit a human-facing bounded walkthrough artifact for review runs that summarizes the change purpose, changed files, notable risk areas, CI status, inline-comment coverage, suggested labels/reviewers when policy enables them, and optional lightweight sequence or flow summaries derived from bounded observations.

#### Scenario: Walkthrough summarizes changed files [r[code-review.review-walkthrough.scenario.changed-files]]

- GIVEN review input contains bounded changed-file and diff metadata
- WHEN review orchestration writes dashboard artifacts
- THEN it MUST also write a walkthrough artifact or walkthrough section containing file groups, additions/deletions, detected roles, risk summaries, and source artifact paths
- AND it MUST avoid raw unbounded diffs, provider secrets, credentials, and provider-specific position payloads

#### Scenario: Sequence summary is optional and bounded [r[code-review.review-walkthrough.scenario.sequence-summary]]

- GIVEN review policy enables sequence or flow summaries for supported languages
- WHEN Changebot generates a walkthrough
- THEN any sequence summary MUST be derived from bounded parsed observations or validated reasoning output
- AND missing parser support MUST result in an omitted section with a diagnostic rather than a failed review

### Requirement: Pre-merge reviewer lifecycle [r[code-review.pre-merge-reviewer-lifecycle]]

Changebot MUST support a bounded pre-merge lifecycle that can request changes, hold approval, report pending status, or approve only from explicit deterministic review, comment-resolution, and pre-merge check evidence. Provider-specific review-state actions MUST remain adapter effects and MUST be gated by capability negotiation and policy.

#### Scenario: Request changes when blocking findings exist [r[code-review.pre-merge-reviewer-lifecycle.scenario.request-changes]]

- GIVEN review planning emits blocking findings above the configured severity/confidence threshold
- AND provider policy enables reviewer-state publication
- WHEN Changebot prepares publication effects
- THEN it MUST emit a neutral request-changes review-state effect with bounded rationale and source finding ids
- AND providers without equivalent support MUST report a capability mismatch or configured fallback without pretending the change is blocked

#### Scenario: Approval requires resolved findings and passing checks [r[code-review.pre-merge-reviewer-lifecycle.scenario.approval-gated]]

- GIVEN prior Changebot blocking findings have provider resolution evidence or no longer reproduce
- AND required deterministic pre-merge checks pass
- WHEN approval policy is enabled
- THEN Changebot MAY emit a neutral approve review-state effect
- AND it MUST fail closed if resolution evidence, check evidence, authorization, or provider capability is missing

### Requirement: Review knowledge base and scoped instructions [r[code-review.knowledge-base]]

Changebot MUST support bounded repository and organization knowledge artifacts containing code guidelines, learned preferences, issue references, prior review decisions, path-based instructions, and AST-scoped instructions. Knowledge artifacts MUST include provenance, scope, confidence or authority, freshness metadata, and explicit bounds, and MUST be selected deterministically before optional reasoning uses them.

#### Scenario: Guideline files become review criteria [r[code-review.knowledge-base.scenario.guideline-files]]

- GIVEN a repository contains configured guideline files such as `AGENTS.md`, `CLAUDE.md`, `.cursorrules`, or project policy files
- WHEN Changebot builds review context
- THEN the shell MUST read only explicitly configured or discovered allowlisted guideline paths within bounds
- AND it MUST normalize them into bounded knowledge observations with source paths and digests

#### Scenario: Learned preference is scoped and auditable [r[code-review.knowledge-base.scenario.learning-scope]]

- GIVEN an authorized reviewer states a durable project preference in an interaction
- WHEN Changebot proposes a learning
- THEN it MUST write a report-only learning suggestion with repository or organization scope, provenance event id, confidence, expiration/review metadata, and affected selectors
- AND it MUST NOT silently mutate global memory or apply the learning to unrelated repositories

#### Scenario: Path and AST instructions are matched deterministically [r[code-review.knowledge-base.scenario.path-ast-instructions]]

- GIVEN knowledge policy contains path glob rules or AST selector rules
- WHEN review context is assembled for a finding or file
- THEN Changebot MUST attach only matching bounded instructions
- AND invalid selectors, overbroad matches, or over-limit instruction sets MUST produce structured diagnostics

### Requirement: Analyzer catalog for review and security findings [r[code-review.analyzer-catalog]]

Changebot MUST support a bounded catalog of configured linter, quality, security, and static-analysis tool adapters whose outputs are normalized into review/security observations with declared capabilities, severities, provenance, and no-mutation evidence. Analyzer results MUST remain advisory or report-only unless explicit policy grants gate authority.

#### Scenario: Analyzer descriptor declares capabilities [r[code-review.analyzer-catalog.scenario.descriptor-capabilities]]

- GIVEN an analyzer adapter is configured
- WHEN Changebot validates the adapter descriptor
- THEN it MUST require tool kind, version or version command, supported languages, finding categories, severity mapping, execution mode, output schema, bounds, and mutation capability declaration
- AND unsupported descriptors MUST fail config lint before tool execution

#### Scenario: Security finding is normalized [r[code-review.analyzer-catalog.scenario.security-finding-normalized]]

- GIVEN a supported security scanner emits a bounded finding artifact
- WHEN Changebot imports or executes the analyzer
- THEN it MUST normalize accepted findings into workspace-relative paths, optional line spans, severity, CWE/CVE or rule ids when available, remediation text, provenance, and source artifact references
- AND malformed, oversized, or secret-bearing fields MUST be rejected or redacted before review planning

### Requirement: Issue workflow [r[code-review.issue-workflow]]

Changebot MUST support bounded issue creation, issue enrichment, and issue-planning workflows as report-first artifacts that can optionally publish to supported providers through explicit capability and credential gates.

#### Scenario: Finding can create issue draft [r[code-review.issue-workflow.scenario.issue-draft]]

- GIVEN a review, analyzer, CI, or radar finding is not appropriate for a change-request comment
- WHEN policy enables issue drafting
- THEN Changebot MUST produce a neutral issue draft with title, body, labels, source finding ids, severity, repository ref, and deduplication key
- AND provider publication MUST remain disabled until explicit issue publication config and capabilities pass validation

#### Scenario: Existing issue is enriched [r[code-review.issue-workflow.scenario.issue-enrichment]]

- GIVEN a provider issue or configured issue artifact is linked to a change request
- WHEN Changebot enriches the issue
- THEN it MUST add bounded context, related findings, proposed plan steps, and source artifact references
- AND it MUST avoid raw provider payloads, credentials, and unbounded conversation history

#### Scenario: Issue planner produces implementation plan [r[code-review.issue-workflow.scenario.issue-planner]]

- GIVEN an issue draft or fetched issue plus bounded repository knowledge
- WHEN issue planning runs
- THEN Changebot MUST produce a bounded plan artifact with goals, non-goals, affected areas, risks, verification commands, and open questions
- AND any reasoning used to draft the plan MUST be validated before publication or downstream implementation use
