# architecture Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Functional Core Boundary [r[architecture.functional-core-boundary]]

`changebot-core` MUST contain deterministic domain types and planning functions only. It MUST NOT perform filesystem, network, Git, forge API, scheduler, wall-clock, package-manager, or Hermes operations.

#### Scenario: Core emits effects as data [r[architecture.functional-core-boundary.scenario.effects-as-data]]

- GIVEN repository metadata, dependency observations, policy options, and an injected timestamp
- WHEN the core plans an update run
- THEN it returns an update plan and explicit effect descriptions for the shell to perform
- AND it does not perform the effects itself

#### Scenario: Core rejects ambient dependencies [r[architecture.functional-core-boundary.scenario.no-ambient-io]]

- GIVEN a core planning function
- WHEN it needs time, configuration, release metadata, or Hermes guidance
- THEN those inputs are supplied as arguments or prior observations
- AND the core does not read ambient process state

### Requirement: Imperative Shell Boundary [r[architecture.imperative-shell-boundary]]

`changebot-std` and the root binary SHALL perform all side effects by interpreting core effect descriptions and feeding validated observations back into the core.

#### Scenario: Shell interprets effects [r[architecture.imperative-shell-boundary.scenario.interprets-effects]]

- GIVEN a core plan containing Git, forge, package-manager, check, and Hermes effect descriptions
- WHEN the shell executes the plan
- THEN each effect is handled by the matching adapter
- AND adapter results are validated before being passed back into core logic

### Requirement: Tiger Style Bounds [r[architecture.tigerstyle-bounds]]

Every run MUST apply explicit bounds for repositories, manifests, dependency candidates, update batches, review files, review hunks, review comments, retries, repair attempts, release-note context, CI log context, generated diff size, and queued change requests.

#### Scenario: Bound violation fails closed [r[architecture.tigerstyle-bounds.scenario.bound-violation]]

- GIVEN an update run with more candidates than the configured maximum
- WHEN planning evaluates the run
- THEN it returns a structured bound violation
- AND it does not produce unbounded shell effects

#### Scenario: Retry limits are explicit [r[architecture.tigerstyle-bounds.scenario.retry-limits]]

- GIVEN a failing check or transient adapter failure
- WHEN retry policy is evaluated
- THEN the maximum attempts and backoff policy are explicit inputs
- AND the plan escalates instead of retrying indefinitely

### Requirement: Workflow Model [r[architecture.workflow-model]]

The core MUST model dependency updates, code review, CI failure triage, and security patching as explicit workflow kinds that share neutral planning, policy, and effect-description infrastructure.

#### Scenario: Dependency update can request review [r[architecture.workflow-model.scenario.update-requests-review]]

- GIVEN a dependency update plan has produced a change request
- WHEN policy requires automated review before human notification
- THEN the next workflow can consume the neutral change request and diff observations as code review input
- AND no workflow depends on GitHub-specific pull-request terminology

#### Scenario: Workflow kind selects bounded policy [r[architecture.workflow-model.scenario.workflow-policy]]

- GIVEN a run policy containing dependency-update and code-review limits
- WHEN a workflow is planned
- THEN the core applies the bounds for that workflow kind explicitly
- AND unsupported workflow kinds return structured errors instead of falling through to defaults

### Requirement: Explicit Error Surface [r[architecture.explicit-error-surface]]

The system MUST use explicit error enums for core validation, planning, adapter capability mismatch, policy rejection, and shell execution failures.

#### Scenario: Invalid configuration is structured [r[architecture.explicit-error-surface.scenario.invalid-configuration]]

- GIVEN a configuration with ambiguous grouping policy or missing bounds
- WHEN the core validates it
- THEN validation returns a structured error identifying the invalid field
- AND no repository effects are produced
