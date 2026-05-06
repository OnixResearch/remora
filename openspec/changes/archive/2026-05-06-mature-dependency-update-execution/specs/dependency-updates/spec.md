## ADDED Requirements

### Requirement: Guarded Dependency Update Execution [r[guarded-dependency-update-execution]]
The system MUST support bounded dependency update execution that discovers update candidates, prepares an update branch, runs configured checks, and produces publication-ready change evidence without requiring forge publication.

#### Scenario: Candidate discovery is bounded and deterministic [r[guarded-dependency-update-execution.scenario.discovery-bounded]]
- GIVEN a repository with supported package manifests
- WHEN Changebot scans for dependency update candidates
- THEN it MUST cap manifest count, dependency count, candidate count, command output, and unsupported ecosystem diagnostics

#### Scenario: Update branch records evidence [r[guarded-dependency-update-execution.scenario.branch-evidence]]
- GIVEN an update candidate is selected
- WHEN Changebot applies the update in a repository worktree
- THEN it MUST write bounded evidence for files changed, commands executed, resulting commit identity, dirty state, and rollback or failure reason

#### Scenario: Publication is optional [r[guarded-dependency-update-execution.scenario.publication-optional]]
- GIVEN an update branch and check evidence exist
- WHEN no forge publication adapter is configured
- THEN Changebot MUST still emit a publication-ready draft artifact and MUST NOT require provider credentials
