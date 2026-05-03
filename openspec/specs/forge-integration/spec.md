# forge-integration Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Forge-Neutral Model [r[forge-integration.neutral-model]]

Core types MUST model repositories, branches, commits, diffs, reviews, comments, labels, statuses, and change requests with forge-neutral names and capability flags. Forge-specific names SHALL be confined to adapter mapping layers.

#### Scenario: GitHub pull request maps to neutral change request [r[forge-integration.neutral-model.scenario.github-mapping]]

- GIVEN a GitHub pull request returned by the GitHub adapter
- WHEN the adapter exposes it to core-facing code
- THEN it is represented as a neutral `ChangeRequest`
- AND GitHub-specific fields are either mapped to neutral capabilities or stored as adapter metadata

#### Scenario: GitLab merge request maps to same neutral type [r[forge-integration.neutral-model.scenario.gitlab-mapping]]

- GIVEN a GitLab merge request returned by the GitLab adapter
- WHEN the adapter exposes it to core-facing code
- THEN it is represented as the same neutral `ChangeRequest` shape used for GitHub
- AND planning logic does not branch on GitLab-specific terminology

### Requirement: Multiple Forge Adapters [r[forge-integration.multiple-adapters]]

The shell SHALL support replaceable forge adapters and MUST NOT require GitHub to be present for repositories hosted on GitLab, Forgejo/Gitea, or plain Git remotes.

#### Scenario: Forgejo repository update [r[forge-integration.multiple-adapters.scenario.forgejo-update]]

- GIVEN repository configuration selects a Forgejo-compatible adapter
- WHEN an update plan requests a change request
- THEN the shell uses the Forgejo/Gitea API mapping
- AND no GitHub API concepts are required by the core plan

#### Scenario: Patch-only workflow [r[forge-integration.multiple-adapters.scenario.patch-only]]

- GIVEN repository configuration selects patch-only mode
- WHEN an update plan is ready for publication
- THEN the shell produces a patch series or branch artifact
- AND the core still records the publication as a neutral change request outcome

### Requirement: Capability Negotiation [r[forge-integration.capability-negotiation]]

Adapters MUST declare supported capabilities such as draft change requests, labels, reviewers, assignees, status checks, inline review comments, review submission, comment resolution, branch protection discovery, and auto-merge.

#### Scenario: Unsupported capability is rejected [r[forge-integration.capability-negotiation.scenario.unsupported-capability]]

- GIVEN policy requires draft change requests
- AND the selected adapter does not support drafts
- WHEN the core validates adapter capabilities against policy
- THEN it returns a structured capability mismatch
- AND the shell does not publish a non-draft change request silently

#### Scenario: Inline review comments fall back safely [r[forge-integration.capability-negotiation.scenario.inline-review-fallback]]

- GIVEN policy allows automated code review
- AND the selected adapter does not support inline review comments
- WHEN a review plan contains file-and-line findings
- THEN the plan uses summary-only publication or human escalation
- AND the shell does not assume GitHub-style review APIs exist
