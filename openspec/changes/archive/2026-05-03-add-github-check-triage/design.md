## Context

GitHub exposes pull request metadata/diff and check runs through provider-specific REST routes. Changebot already has neutral `CheckFailureObservation` and `plan_ci_failure_triage_run`, but review orchestration does not pass provider failures into review planning.

## Goals / Non-Goals

**Goals:**
- Keep check retrieval shell-bound and bounded.
- Keep CI triage effects pure in `changebot-core`.
- Avoid unbounded GitHub log downloads; use bounded check-run output summary/text only for this slice.

**Non-Goals:**
- Full GitHub Actions job log artifact download.
- Inline status/check UI mutation.
- GitHub-only core domain terminology.

## Decisions

### 1. Defaulted neutral CI failures on review input

**Choice:** Add `ci_failures: Vec<CheckFailureObservation>` to `CodeReviewInput` with `#[serde(default)]`.
**Rationale:** Review orchestration can carry provider-observed failures without inventing a separate CLI artifact path, while existing JSON remains compatible.
**Alternative:** Add a new `ci-triage` command only. Rejected for this slice because the user asked for review orchestration end-to-end.

### 2. GitHub check-run summaries only

**Choice:** Fetch `GET /repos/{owner}/{repo}/commits/{sha}/check-runs` and map failing conclusions using bounded `output.summary`/`output.text` excerpts.
**Rationale:** This is deterministic, small, and does not require paginating Actions job logs.
**Alternative:** Fetch Actions logs. Deferred because logs are larger, paginated/artifact-like, and need separate retention/security policy.

## Risks / Trade-offs

**Incomplete logs** → The adapter records a bounded summary/text excerpt and Hermes gets enough context for first-pass triage. Full log retrieval can be a later provider-specific slice.

**Provider vocabulary leakage** → Only `changebot-std/src/github.rs` uses GitHub route/status terminology; `changebot-core` continues with `CheckFailureObservation`.
