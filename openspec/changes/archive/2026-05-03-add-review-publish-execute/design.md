## Context

`changebot review` already parses `CodeReviewInput`, creates a pure `CodeReviewPlan`, extracts Hermes requests, and validates neutral review publication effects in memory. Commit `78ad993` added concrete Forgejo/Gitea `ForgeClient` methods for review comments and summaries.

## Decisions

### Explicit execute mode

`--publish-execute` is a new review mode and remains mutually exclusive with all other review modes. It requires `--config`; unlike `--publish-dry-run`, it must not infer provider settings from the review input.

### Provider readiness before token resolution

The CLI validates operator config, bounds, repository identity, provider support, and planned effect support before constructing the real Forgejo/Gitea client. Unsupported review patch effects fail closed because Forgejo/Gitea review patch publication is not implemented.

### Shared bounded publication loop

Dry-run and execute use a shared loop over planned effects and a supplied `ForgeClient`. Dry-run uses the in-memory contract fixture; execute uses `ForgejoForgeClient<UreqHttpTransport>`. Non-publication effects are counted as skipped.

## Risks

- Provider APIs may differ across Forgejo/Gitea versions. Mitigation: keep adapter tests at request/response boundary and fail closed on malformed responses.
- Review patches are not real provider artifacts yet. Mitigation: reject them in execute mode rather than silently dropping them.
