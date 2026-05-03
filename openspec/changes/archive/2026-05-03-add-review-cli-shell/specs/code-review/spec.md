## MODIFIED Requirements

### Requirement: Code Review Workflow [r[code-review.workflow]]

The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, produces bounded review findings, and exposes shell commands for review planning, Hermes-assisted review requests, and neutral dry-run publication of review effects.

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
