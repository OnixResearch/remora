## Why

Changebot can now anchor additions and unchanged context lines, but deletion-only findings still cannot target explicit provider-observed old-side lines. Providers that support left-side inline comments should receive bounded neutral left anchors instead of forcing fallback.

## What Changes

- Emit neutral left-side inline anchors while parsing deletion lines in provider diffs.
- Preserve right-side addition/context behavior and explicit anchor caps.
- Publish left anchors only through providers with explicit old-side support; otherwise fall back.

## Capabilities

### Modified Capabilities
- `code-review.findings-comments`: observed diff anchors include deletion-side metadata when supported.
- `forge-integration.review-comment-channel-evidence`: provider adapters expose old-side inline publication support without guessing.

## Impact

- **Files**: GitHub/Forgejo diff parsers, docs, OpenSpec specs.
- **APIs**: No serialized schema change; uses existing `ReviewInlineSide::Left`.
- **Testing**: Focused provider diff/parser and inline request tests plus full workspace verification.
