## Why

Review publication reports already show whether each comment used inline or issue-thread publication. Operators still need machine-readable routing reasons for dashboards and audits, especially when an intended inline comment is downgraded to issue-thread fallback.

## What Changes

- Add bounded, neutral per-comment routing reason codes to review publication report details.
- Keep existing channel evidence and URLs compatible.
- Avoid raw provider payloads, secrets, and provider-specific position payloads.

## Impact

- Files: `src/cli.rs`, docs, code-review OpenSpec.
- APIs: JSON report additive field on `comment_details[]`.
- Testing: CLI report regression plus full Rust/OpenSpec/Nix verification.
