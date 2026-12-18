## MODIFIED Requirements

### Requirement: Forgejo/Gitea Change Request Adapter [r[forge-integration.forgejo-change-request-adapter]]
The shell MUST support a Forgejo/Gitea-compatible adapter that maps neutral `ChangeRequestDraft`, review input retrieval, review comment, review summary values, bounded commit status retrieval, open change request discovery, and explicit inline review anchors into bounded provider API calls while keeping `changebot-core` forge-neutral.

#### Scenario: Anchored inline review comment [r[forge-integration.forgejo-change-request-adapter.scenario.inline-review-comment]]
- GIVEN the Forgejo/Gitea adapter declares inline review comment support
- AND a review comment draft has neutral inline anchor metadata containing commit id, file path, one-based line, and side
- WHEN the shell publishes the review comment
- THEN it MUST target the pull review endpoint with explicit path, commit id, body, and exactly one old or new position field
- AND it MUST preserve token redaction and bounded response validation.

#### Scenario: Inline review fallback stays safe [r[forge-integration.forgejo-change-request-adapter.scenario.inline-review-fallback]]
- GIVEN the Forgejo/Gitea adapter lacks inline review comment support or the comment lacks anchor metadata
- WHEN the shell publishes the review comment
- THEN it MUST use the bounded issue-thread fallback or fail closed if comments are disabled
- AND it MUST NOT fabricate provider line positions.
