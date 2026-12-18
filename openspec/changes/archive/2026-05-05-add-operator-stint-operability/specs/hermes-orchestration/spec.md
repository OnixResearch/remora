## ADDED Requirements

### Requirement: Operator stint artifacts [r[hermes-orchestration.operator-stint-artifacts]]

Changebot MUST support a shell-side operator stint workflow that writes bounded, scheduler-friendly artifacts describing the stint objective, selected workflow, repo context snapshot, active OpenSpec queue summary, budget state, stage receipts, and final status under an explicit operator-provided state directory.

#### Scenario: Autonomous stint writes resume packet [r[hermes-orchestration.operator-stint-artifacts.scenario.resume-packet]]

- GIVEN an operator starts an autonomous Changebot stint with an explicit repository root and state directory
- WHEN the stint records its initial context
- THEN Changebot MUST write a bounded `repo-resume.json` artifact containing branch/ref status, active OpenSpec names and task counts, configured verification commands or policy references, known latest dashboard pointers, and redacted environment metadata
- AND it MUST NOT require scraping chat transcripts or human prose summaries to resume the next run

#### Scenario: Budget threshold checkpoints instead of mutating [r[hermes-orchestration.operator-stint-artifacts.scenario.budget-checkpoint]]

- GIVEN a stint has reached a configured tool, time, context, or stage budget threshold
- WHEN a mutable stage would otherwise start
- THEN Changebot MUST write a checkpointed stint status with the blocked stage, current artifacts, and one recommended next action
- AND it MUST NOT execute new mutable repository, forge, or reasoning side effects unless an explicit resume invocation supplies the checkpoint state

### Requirement: Policy maintenance suggestions [r[hermes-orchestration.policy-maintenance-suggestions]]

Changebot MUST treat post-run policy, documentation, memory, and skill maintenance as bounded operator-visible suggestions unless a later explicit side-effect gate authorizes applying them.

#### Scenario: Skill suggestion is report-only [r[hermes-orchestration.policy-maintenance-suggestions.scenario.report-only]]

- GIVEN a stint encounters a reusable command, pitfall, or project convention
- WHEN post-run review is written
- THEN Changebot MAY include a bounded skill or policy suggestion with rationale, target scope, and supporting receipt paths
- AND it MUST NOT mutate global Hermes memory, global skills, or repo policy files without a separate explicit apply command or operator-reviewed patch
