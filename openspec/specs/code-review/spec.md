# code-review Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Code Review Workflow [r[code-review.workflow]]

The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, produces bounded review findings, and publishes neutral review comments through shell forge adapters.

#### Scenario: Review plan from diff observations [r[code-review.workflow.scenario.plan-from-diff]]

- GIVEN a neutral change request observation, bounded diff observations, repository policy, and check results
- WHEN the core plans a code review run
- THEN it returns a review plan containing findings, summaries, and explicit review publication effects
- AND it does not fetch diffs, call forge APIs, run checks, or call Hermes directly

#### Scenario: Review is skipped when bounds are exceeded [r[code-review.workflow.scenario.bound-exceeded]]

- GIVEN a change request diff larger than the configured maximum files, hunks, lines, or bytes
- WHEN the core evaluates review eligibility
- THEN it returns a structured bound violation or escalation
- AND it does not emit unbounded review comments or Hermes requests

### Requirement: Review Findings and Comments [r[code-review.findings-comments]]

Review output MUST distinguish deterministic findings, Hermes-assisted findings, human escalation notes, and forge publication effects. Comments MUST reference neutral file paths and line ranges without requiring GitHub-specific review APIs.

#### Scenario: Finding becomes neutral comment draft [r[code-review.findings-comments.scenario.comment-draft]]

- GIVEN a validated review finding with severity, category, file path, line range, rationale, and suggested remediation
- WHEN publication is allowed by policy and adapter capability
- THEN the core emits a neutral `PostReviewComment` or `SubmitReview` effect description
- AND the shell maps it to the selected forge's review/comment API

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
