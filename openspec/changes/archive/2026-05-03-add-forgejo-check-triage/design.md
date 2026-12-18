## Context

`changebot-std/src/github.rs` fetches GitHub PR head check runs and maps failed conclusions to neutral `CheckFailureObservation`. `changebot-std/src/forgejo.rs` already fetches pull metadata and diff, but it drops CI context by setting `ci_failures: Vec::new()`.

## Decisions

### 1. Use Forgejo/Gitea commit statuses as first parity slice

**Choice:** Fetch one bounded page from `/repos/{owner}/{repo}/statuses/{head_sha}` after PR metadata is parsed.

**Rationale:** Commit statuses are the common Forgejo/Gitea CI abstraction and are enough to feed neutral CI failure triage without provider-specific log APIs.

**Alternative:** Fetch Forgejo Actions task logs now. Rejected because log endpoints vary more and require new artifact-size and authentication semantics.

### 2. Require PR head SHA for status retrieval

**Choice:** Extend the Forgejo pull branch parser to require `head.sha` during review input fetch.

**Rationale:** Statuses must be tied to the exact reviewed head commit. Missing SHA should fail closed instead of silently producing incomplete CI triage.

### 3. Keep mapping shell-only and bounded

**Choice:** Provider status states stay in `changebot-std`; core receives only neutral `CheckFailureObservation` entries. Failed states are `failure` and `error`; success/pending/warning-like states are ignored for triage.

**Rationale:** Preserves the FCIS boundary and avoids provider-specific enums in `changebot-core`.

## Risks

- Some Forgejo/Gitea instances may not expose statuses for a PR head commit. Mitigation: fail with a structured provider status error in execute paths; operators can keep dry-run or disable provider-backed fetch until configured.
- Status descriptions can be sparse. Mitigation: include bounded context/description/target URL excerpts and leave full logs as future work.
