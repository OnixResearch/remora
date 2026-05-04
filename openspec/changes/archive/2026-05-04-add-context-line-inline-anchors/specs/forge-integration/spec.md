## MODIFIED Requirements

### Requirement: GitHub change request adapter [r[forge-integration.github-change-request-adapter]]
The shell MUST support a GitHub adapter that maps neutral `ChangeRequestDraft`, review input retrieval, review comment, review summary values, bounded check-run retrieval, bounded open pull request discovery, and bounded inline review metadata to GitHub REST API requests without leaking GitHub-specific terminology into the core. GitHub diff parsing MUST record bounded inline anchors for provider-observed additions and unchanged context lines, and MUST NOT record deletion-only anchors until old-side semantics are explicitly modeled.

#### Scenario: Inline diff anchors are observed [r[forge-integration.github-change-request-adapter.scenario.inline-diff-anchors]]
- GIVEN a fetched GitHub diff containing added lines and unchanged context lines
- WHEN the adapter converts the diff into neutral review input
- THEN it MUST record bounded right-side inline anchors for those added and context lines
- AND it MUST preserve existing bounds for files, hunks, changed lines, bytes, and inline anchors

### Requirement: Forgejo/Gitea change request adapter [r[forge-integration.forgejo-change-request-adapter]]
The shell MUST support a Forgejo/Gitea-compatible adapter that maps neutral `ChangeRequestDraft`, review input retrieval, review comment, review summary values, bounded commit status retrieval, open change request discovery, and bounded inline review metadata to Forgejo/Gitea-compatible REST API requests without leaking provider-specific terminology into the core. Forgejo/Gitea diff parsing MUST record bounded inline anchors for provider-observed additions and unchanged context lines, and MUST NOT record deletion-only anchors until old-side semantics are explicitly modeled.

#### Scenario: Inline diff anchors are observed [r[forge-integration.forgejo-change-request-adapter.scenario.inline-diff-anchors]]
- GIVEN a fetched Forgejo/Gitea diff containing added lines and unchanged context lines
- WHEN the adapter converts the diff into neutral review input
- THEN it MUST record bounded right-side inline anchors for those added and context lines
- AND it MUST preserve existing bounds for files, hunks, changed lines, bytes, and inline anchors
