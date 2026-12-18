## MODIFIED Requirements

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
