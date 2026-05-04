## Why

Review planning can emit bounded escalation effects when requested inline comments fall back to summary output, but operators currently need to inspect raw plan effects to understand the fallback reason. Review reports should expose those notes directly.

## What Changes

- Add bounded escalation-note summary fields to review report JSON.
- Preserve raw plan/effect compatibility while making operator audit easier.
- Document the report shape and verification.

## Impact

- Files: `src/cli.rs`, review docs, code-review OpenSpec.
- APIs: additive JSON fields in review report artifacts.
- Testing: focused CLI tests plus full workspace verification.
