## Context

`review-schedule` processes explicit configured repositories and change-request ids. GitHub and Forgejo/Gitea adapters already fetch concrete review inputs once an id is known.

## Goals

- Allow configured repositories to discover open change requests explicitly.
- Keep discovery bounded by `RunBounds.max_queued_change_requests` and per-repository discovery limits.
- Keep provider-specific API details in `changebot-std`/CLI shell code.
- Do not resolve provider tokens during `review-schedule --dry-run`.

## Non-Goals

- No background daemon or recursive scheduler.
- No unbounded repo/org-wide crawl.
- No core-domain provider API concepts.
- No persisted secrets or token values.

## Decisions

### Explicit per-repository discovery

Each scheduled repository gains `discover_open_change_requests`, `discovery_base_branch`, and `discovery_limit`. Discovery is disabled by default and only lists open requests targeting the configured base branch unless an explicit base override is provided.

### Provider shell methods

GitHub uses `GET /repos/{owner}/{repo}/pulls?state=open&base=<branch>&per_page=<limit>`. Forgejo/Gitea uses `GET /api/v1/repos/{owner}/{repo}/pulls?state=open&base=<branch>&limit=<limit>`. Responses are parsed into bounded neutral ids before schedule expansion.

### Dry-run remains token-free

Dry-run validates discovery configuration but does not call providers or resolve tokens. Execute mode expands discovery before scheduling items and records discovered ids in the normal run list/report.

## Risks / Trade-offs

- Provider pagination differs; this slice fetches only one explicitly bounded page.
- Duplicate explicit/discovered ids are deduplicated per invocation to avoid repeat runs.
- Provider API schema differences are handled in adapter-specific tests.
