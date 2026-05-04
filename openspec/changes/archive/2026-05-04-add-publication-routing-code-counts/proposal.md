## Why

Review publication reports now explain each posted comment's inline or issue-thread routing with a stable `routing_reason_code`. Dashboard consumers still need a bounded aggregate summary so they can alert on fallback spikes without scanning every comment detail.

## What Changes

- Add bounded `routing_reason_code_counts` to `review-publish-report.json`.
- Count existing per-comment routing reason codes in deterministic order.
- Keep individual `comment_details` unchanged and provider-neutral.

## Impact

- Files: `src/cli.rs`, docs, code-review spec.
- APIs: Review publication report JSON gains an additive field.
- Testing: focused CLI publication report regression plus full cargo/OpenSpec/Nix checks.
