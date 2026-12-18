## Context

The guarded execution path already runs effects in an isolated Git worktree, summarizes mutations, creates a local commit, and prepares provider-neutral ChangeRequest drafts. Provider publication now accepts guarded execution reports, but those reports do not prove that a remote forge can resolve the branch.

## Decisions

### Explicit push remote

**Choice:** Add an optional push request to isolated execution and expose it in CLI as `apply --push-remote <remote>`.

**Rationale:** This avoids ambient remote inference and keeps the side effect opt-in. The branch name remains the provider-neutral ChangeRequest draft branch and must match the prepared commit branch.

**Rejected:** Always push to `origin`. That would violate Changebot's no-ambient-default policy.

### Push after commit, before cleanup

**Choice:** Run `git push <remote> HEAD:refs/heads/<branch>` after successful commit preparation and before worktree cleanup.

**Rationale:** The isolated worktree still exists, so cleanup can run after both commit and push evidence are captured. A push failure aborts the run and triggers cleanup.

### Bounded evidence

**Choice:** Store a small `PreparedGitPush` record with remote, ref, commit id, and bounded provider output bytes.

**Rationale:** Publication can carry evidence without preserving secrets or unbounded logs.

## Risks

- Remote push has external side effects. Mitigation: require explicit flag and cover with local bare remote tests only.
- Remote names/URLs may contain credentials. Mitigation: record only the explicit remote identifier as operator supplied; docs prohibit credential-bearing URLs and recommend named remotes.
