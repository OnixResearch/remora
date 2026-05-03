# code-review Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Code Review Workflow [r[code-review.workflow]]

The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, produces bounded review findings, and exposes shell commands for review planning, Hermes-assisted review requests, neutral dry-run publication of review effects, and explicit provider-backed review publication execution.

#### Scenario: Review plan from diff observations [r[code-review.workflow.scenario.plan-from-diff]]

- GIVEN a neutral change request observation, bounded diff observations, repository policy, and check results
- WHEN the core plans a code review run
- THEN it returns a review plan containing findings, summaries, and explicit review publication effects
- AND it does not fetch diffs, call forge APIs, run checks, or call Hermes directly

#### Scenario: Review command emits bounded artifacts [r[code-review.workflow.scenario.review-command-artifacts]]

- GIVEN a bounded `CodeReviewInput` JSON file
- WHEN an operator invokes the review shell command in dry-run mode
- THEN Changebot MUST emit a bounded JSON report containing the review plan and extracted Hermes requests
- AND it MUST NOT call Hermes or forge providers in dry-run mode

#### Scenario: Review command gates side effects explicitly [r[code-review.workflow.scenario.review-command-side-effect-gates]]

- GIVEN a review plan with `AskHermes`, `PostReviewComment`, `SubmitReview`, or `ProduceReviewPatch` effects
- WHEN the operator requests Hermes execution or dry-run publication
- THEN Changebot MUST require explicit flags for those stages
- AND dry-run publication MUST validate neutral review effects without resolving provider tokens or calling forge APIs

#### Scenario: Provider-backed review publication execute [r[code-review.workflow.scenario.publish-execute]]

- GIVEN a bounded review input and an explicit enabled Forgejo/Gitea publication config matching the review repository
- WHEN the operator runs `changebot review --input <file> --config <config> --publish-execute`
- THEN the CLI MUST validate config, bounds, repository identity, capabilities, and planned review effects before resolving credentials or calling the provider
- AND it MUST publish review comments and summaries through the configured forge adapter only after those validations pass
- AND it MUST return bounded neutral publication evidence
- AND it MUST fail closed for missing config, disabled publication, repository mismatch, unsupported provider effects, missing credentials, or provider errors

#### Scenario: Dry-run remains provider-free [r[code-review.workflow.scenario.publish-dry-run-provider-free]]

- GIVEN a bounded review input
- WHEN the operator runs `changebot review --publish-dry-run`
- THEN the CLI MUST validate neutral review publication effects without resolving credentials or calling a provider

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
