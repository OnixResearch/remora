## Context

Inline provider review comments need more than a file path and one-based source line. GitHub requires a pull request number, commit id, path, line, and side. Forgejo/Gitea support differs and should not be guessed without an explicit endpoint contract.

## Decisions

### Neutral anchor as data

**Choice:** Add an optional `ReviewInlineAnchor` to `ReviewCommentDraft` and bounded `DiffInlineAnchor` observations to `DiffFileObservation`.

**Rationale:** Core can remain provider-neutral and deterministic: it only attaches an inline anchor when the diff observation already proves the provider position. Shell adapters decide whether that neutral anchor can be mapped to provider endpoints.

### GitHub first, Forgejo fallback

**Choice:** Map anchored GitHub comments to `POST /repos/{owner}/{repo}/pulls/{pull_number}/comments`; keep unanchored comments and Forgejo/Gitea comments as issue-thread comments.

**Rationale:** This gives a verified first true-inline path without inventing unverified Forgejo/Gitea position semantics.

### Compatibility

**Choice:** New fields are optional/defaulted. Existing review JSON without anchors remains accepted and produces summary fallback rather than fabricated inline comments.

## Risks

- **Provider position drift:** mitigated by requiring explicit commit id and side in the anchor.
- **Comment spam:** bounded by existing `max_review_comments`; anchor count is also bounded.
- **Compatibility:** optional serde defaults preserve older inputs.
