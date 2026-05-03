## Context

`ForgejoForgeClient` already opens ChangeRequests through the Forgejo/Gitea pulls API, but review-related trait methods fail with capability mismatches. `changebot review --publish-dry-run` intentionally uses `InMemoryForgeClient`; provider-backed publication belongs in `changebot-std`.

## Decisions

### 1. Use the Forgejo/Gitea issue-comments endpoint for review summaries and comments

**Choice:** Map neutral review comments and review submissions to `POST /api/v1/repos/{owner}/{repo}/issues/{change_request_id}/comments` with a bounded JSON body.

**Rationale:** Forgejo/Gitea ChangeRequests are pull requests backed by issue comment threads, and the current neutral drafts do not carry provider-specific review metadata such as head commit IDs. This gives operators a real, bounded provider path without pretending unsupported inline review semantics exist.

**Alternative:** Implement inline pull review comments immediately. Rejected for this slice because the neutral core lacks provider-specific commit/position fields and would need a separate diff-fetch/position mapping change.

### 2. Preserve explicit capability and credential gates

**Choice:** Require `comments` for both summary and comment publication. Require `inline_review_comments` only if a later inline endpoint is implemented. Resolve tokens only after config, repository, capability, and draft validation pass.

**Rationale:** Dry-run/token-free validation and fail-closed behavior are established Changebot policy.

## Risks / Trade-offs

- **Not truly inline:** Comments include file/line context in the body but are posted as provider discussion comments. Mitigation: document the mapping and keep inline review endpoints as a future slice.
- **Provider response variability:** Parse only `id` and `html_url`, validate success status and bounds, and fail closed on malformed responses.
