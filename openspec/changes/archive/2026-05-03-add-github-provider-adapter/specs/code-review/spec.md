## MODIFIED Requirements

### Requirement: Code Review Workflow [r[code-review.workflow]]

The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, produces bounded review findings, and exposes shell commands for provider-backed review input retrieval, scheduler-friendly review orchestration, review planning, Hermes-assisted review requests, neutral dry-run publication of review effects, and explicit provider-backed review publication execution.

#### Scenario: Scheduler-friendly review orchestration [r[code-review.workflow.scenario.review-orchestration]]

- GIVEN an explicit state directory and exactly one review input source, either a saved `CodeReviewInput` file or an enabled Forgejo/Gitea or GitHub config plus change-request id
- WHEN the operator runs review orchestration
- THEN Changebot MUST persist fixed bounded artifacts for the review input, review report, extracted Hermes requests, optional Hermes report, optional publication report, and top-level orchestration report
- AND it MUST keep Hermes execution and review publication as explicit opt-in stages
- AND it MUST fail closed for missing config, conflicting input sources, malformed inputs, oversized artifacts, unsupported providers, and publication or Hermes mode conflicts
