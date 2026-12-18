## ADDED Requirements

### Requirement: Local Git Repository Adapter [r[local-git-repository-adapter]]
The system MUST support repositories that are not attached to a forge by modeling local or remote Git-only capabilities separately from provider-backed change request capabilities.

#### Scenario: Git-only repository can produce reviewable artifacts [r[local-git-repository-adapter.scenario.reviewable-artifacts]]
- GIVEN a configured Git-only repository with no forge provider
- WHEN Changebot prepares an update or review run
- THEN it MUST produce branch, commit, diff, check, and draft artifacts without attempting provider discovery, provider credentials, or provider publication

#### Scenario: Optional push evidence is explicit [r[local-git-repository-adapter.scenario.push-explicit]]
- GIVEN a Git-only repository has a configured remote
- WHEN Changebot is asked to push a prepared branch
- THEN it MUST require explicit push policy, remote name, expected ref namespace, and post-push ref verification before recording pushed-ref evidence

#### Scenario: Missing forge capabilities fail closed with actionable status [r[local-git-repository-adapter.scenario.no-forge-status]]
- GIVEN a workflow requests change request publication for a Git-only repository
- WHEN no forge adapter is configured
- THEN Changebot MUST block publication with a stable missing-forge-capability code while preserving local artifacts for manual review
