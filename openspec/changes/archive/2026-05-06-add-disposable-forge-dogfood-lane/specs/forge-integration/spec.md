## ADDED Requirements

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
