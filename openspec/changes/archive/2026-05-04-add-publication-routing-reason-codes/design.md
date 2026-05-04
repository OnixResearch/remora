## Context

`ReviewCommentResult` reports the actual neutral channel selected by a provider adapter or in-memory dry-run client. `ReviewCommentDraft` carries whether an inline anchor was requested and whether that anchor is ranged.

## Decisions

- Compute routing reason codes in the CLI publication report layer, not `changebot-core`.
- Add a stable snake-case enum serialized as JSON.
- Use conservative derivation from neutral data only:
  - `inline_posted` for actual inline publication.
  - `missing_inline_anchor` when issue-thread was used and the draft had no anchor.
  - `range_unsupported` when issue-thread was used for a ranged anchor.
  - `provider_inline_unavailable` when issue-thread was used despite a non-ranged anchor.
- Preserve provider result channel as the source of truth for actual routing.

## Risks

- Provider adapters may fall back for multiple reasons. Mitigation: choose conservative high-level codes and keep the human channel detail intact.
