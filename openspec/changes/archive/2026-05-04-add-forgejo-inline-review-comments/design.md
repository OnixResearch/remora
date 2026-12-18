## Context

Forgejo/Gitea route definitions expose `POST /repos/{owner}/{repo}/pulls/{index}/reviews` with `CreatePullReviewOptions`, including `event`, `body`, `commit_id`, and `comments`. Each comment carries `path`, `body`, `old_position`, and `new_position`. Forgejo interprets `old_position > 0` as a left-side line and `new_position > 0` as a right-side line. This gives an explicit endpoint contract for neutral anchors.

## Goals / Non-Goals

**Goals:**
- Map `ReviewInlineAnchor { commit_id, file_path, line, side }` to Forgejo/Gitea pull-review comment bodies only when `inline_review_comments` is enabled.
- Keep unanchored comments on existing issue-thread fallback.
- Populate right-side anchors from fetched unified diffs using the already-fetched head SHA.

**Non-Goals:**
- Multi-line ranges, replies, pending review batching, or provider-specific core concepts.
- Inferring anchors when the diff/head SHA is absent.

## Decisions

### 1. One anchored comment becomes one submitted comment review

**Choice:** Use `POST /api/v1/repos/{owner}/{repo}/pulls/{index}/reviews` with `event = "COMMENT"`, the anchor commit id, and a single `comments` entry.

**Rationale:** The endpoint accepts comments at creation time and returns a `PullReview` with id/html_url evidence. It avoids extra pending-review lifecycle calls and keeps the `ForgeClient::post_review_comment` interface unchanged.

**Alternative:** Create a pending review, add a comment under `/reviews/{id}/comments`, then submit it. Rejected for this slice because it requires multi-request cleanup semantics and more failure cases.

### 2. Right-side diff anchors only

**Choice:** Parse unified diff hunk right-side line numbers for added lines and attach `ReviewInlineSide::Right` anchors with the known head SHA.

**Rationale:** The current neutral planner matches findings to added-line anchors. Old-side and multi-line support require richer diff metadata and provider behavior tests.

## Risks / Trade-offs

**Provider version drift** → Keep the feature capability-gated and retain fallback when disabled or unanchored.

**Partial publication evidence** → A single inline comment maps to one provider review result; batching can be added later with explicit cleanup semantics.
