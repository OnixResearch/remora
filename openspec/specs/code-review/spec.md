# code-review Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Code Review Workflow [r[code-review.workflow]]

The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, produces bounded review findings, and exposes shell commands for provider-backed review input retrieval, review planning, Hermes-assisted review requests, neutral dry-run publication of review effects, and explicit provider-backed review publication execution.

#### Scenario: Provider-backed review input retrieval [r[code-review.workflow.scenario.provider-review-input-retrieval]]

- GIVEN an explicit enabled Forgejo/Gitea publication config and a bounded change-request id
- WHEN the operator runs review retrieval
- THEN Changebot MUST validate config, repository identity, bounds, and request parameters before resolving credentials or calling the provider
- AND it MUST fetch provider change-request metadata and diff data through bounded shell requests
- AND it MUST map the result into neutral `CodeReviewInput` JSON for the existing review planning command
- AND it MUST fail closed for missing config, disabled publication, unsupported provider, missing credentials, malformed provider responses, oversized diffs, or bound violations

#### Scenario: Bounded review shell planning [r[code-review.workflow.scenario.review-shell-planning]]

- GIVEN a serialized `CodeReviewInput` containing a neutral change-request reference, bounded diff observation, review policy, forge capabilities, and run bounds
- WHEN the operator runs `changebot review --input <review-input.json> --dry-run`
- THEN Changebot MUST plan the pure review workflow and report bounded findings, effects, and extracted Hermes requests without invoking Hermes or a forge provider
- AND it MUST reject malformed input, invalid bounds, unsupported capabilities, and oversized observations before producing downstream effects

#### Scenario: Explicit review Hermes modes [r[code-review.workflow.scenario.review-hermes-modes]]

- GIVEN a valid `CodeReviewInput` whose review plan contains `AskHermes` effects
- WHEN the operator runs `changebot review` with `--hermes-dry-run` or `--hermes-execute`
- THEN Changebot MUST require exactly one mode, validate extracted Hermes requests in dry-run mode without launching Hermes, and execute them only when `--hermes-execute` is explicitly selected
- AND every Hermes response MUST be parsed and validated through the typed Rust schema before inclusion in the report

#### Scenario: Neutral review publication dry-run [r[code-review.workflow.scenario.review-publication-dry-run]]

- GIVEN planned review publication effects from a valid `CodeReviewInput`
- WHEN the operator runs `changebot review --publish-dry-run`
- THEN Changebot MUST validate neutral review comment, summary, and patch effects through the in-memory forge contract
- AND it MUST NOT resolve provider credentials or call provider APIs

#### Scenario: Guarded provider-backed review publication [r[code-review.workflow.scenario.review-publication-execute]]

- GIVEN planned review publication effects and an explicit enabled Forgejo/Gitea config
- WHEN the operator runs `changebot review --publish-execute`
- THEN Changebot MUST validate input bounds, provider support, repository identity, and supported effect kinds before resolving tokens or calling the provider
- AND it MUST publish supported neutral review comments and summaries through bounded Forgejo/Gitea issue-thread comments while failing closed for unsupported provider patch effects or provider errors

### Requirement: Review Findings and Comments [r[code-review.findings-comments]]

Review output MUST distinguish deterministic findings, Hermes-assisted findings, human escalation notes, and forge publication effects. Comments MUST reference neutral file paths and line ranges without requiring GitHub-specific review APIs.

#### Scenario: Finding becomes neutral comment draft [r[code-review.findings-comments.scenario.comment-draft]]

- GIVEN a validated review finding with severity, category, file path, line range, rationale, and suggested remediation
- WHEN publication is allowed by policy and adapter capability
- THEN the core emits a neutral `PostReviewComment` or `SubmitReview` effect description
- AND the shell maps it to the selected forge's review/comment API or to a neutral dry-run publication report

#### Scenario: Low-confidence finding escalates instead of posting [r[code-review.findings-comments.scenario.low-confidence-escalates]]

- GIVEN a review finding below the configured confidence threshold
- WHEN policy disallows low-confidence automated comments
- THEN the plan emits an escalation effect or summary-only review
- AND it does not publish the low-confidence comment directly

### Requirement: Hermes-Assisted Review [r[code-review.hermes-assisted]]

Hermes-assisted review MUST be represented as bounded `AskHermes` effects with explicit purpose, constrained context, and validated response schema before any comment or patch suggestion is published.

#### Scenario: Hermes reviews complex diff [r[code-review.hermes-assisted.scenario.complex-diff]]

- GIVEN a diff segment within configured context limits and deterministic pre-analysis observations
- WHEN policy requests reasoning-heavy review
- THEN the core emits an `AskHermes` effect for review analysis with an expected schema
- AND the shell validates the Hermes response before converting it into findings or comments

#### Scenario: Suggested patch remains explicit effect data [r[code-review.hermes-assisted.scenario.suggested-patch]]

- GIVEN Hermes proposes a code change for a review finding
- WHEN the response validates against patch policy and allowed file bounds
- THEN the shell records a patch-series observation for the core to plan from
- AND applying or publishing the patch remains an explicit shell effect

### Requirement: CI Failure Triage [r[code-review.ci-failure-triage]]

The system MUST support bounded CI failure triage as a code review workflow that summarizes failing checks, asks Hermes for repair guidance when allowed, and produces comments or patch effects only after schema validation.

#### Scenario: Failing check explanation [r[code-review.ci-failure-triage.scenario.explain-failure]]

- GIVEN a change request with failed checks and bounded logs
- WHEN triage policy allows automated explanation
- THEN the plan includes a review summary or Hermes request explaining likely causes
- AND malformed or over-limit logs are rejected or escalated without publication

#### Scenario: Repair attempt limit [r[code-review.ci-failure-triage.scenario.repair-limit]]

- GIVEN a failing check with a configured maximum number of repair attempts
- WHEN the repair attempt count reaches the bound
- THEN the plan escalates to human review
- AND it does not request another Hermes repair loop
