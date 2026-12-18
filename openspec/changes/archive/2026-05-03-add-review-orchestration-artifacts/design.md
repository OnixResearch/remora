## Context

The existing `changebot orchestrate` command persists dependency update artifacts. Review workflows have separate `review-fetch` and `review` commands but no scheduler-friendly wrapper.

## Decisions

### Review orchestration remains a thin CLI shell

**Choice:** Implement a root CLI `review-orchestrate` command that composes existing provider fetch, pure review planning, optional Hermes stage, and optional review publication.

**Rationale:** This preserves `changebot-core` as pure/no_std and avoids a daemon.

### Fixed artifact names

**Choice:** Persist `review-input.json`, `review-report.json`, `review-hermes-requests.json`, optional `review-hermes-report.json`, optional `review-publish-report.json`, and `review-orchestration-report.json`.

**Rationale:** Hermes cron/service jobs can resume and inspect deterministic paths without log scraping.

### Explicit side-effect modes

**Choice:** Require exactly one input source: `--change-request <id>` for provider-backed fetch or `--input <json>` for precomputed input. Hermes and publication stages stay independently opt-in with `--hermes-*` and `--publish-*` flags.

**Rationale:** Fetch/publish provider calls remain visible in CLI intent, while dry planning from a saved input stays possible.

## Risks / Trade-offs

**Duplicate orchestration logic** → Keep helpers small and reuse existing review planning/publication functions.

**Provider calls during cron** → Reuse validation-before-token-provider behavior from `review-fetch` and `review --publish-execute`; document explicit config requirement.
