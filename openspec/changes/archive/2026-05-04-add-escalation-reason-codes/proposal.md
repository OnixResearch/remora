## Why

Review reports now expose escalation notes, but downstream dashboards still need to parse human-readable reason strings to distinguish unanchored inline fallbacks from low-confidence findings or CI repair limits.

## What Changes

- Add bounded machine-readable reason codes to review escalation note JSON.
- Keep existing human reason text for compatibility.
- Preserve provider neutrality and avoid provider payloads/secrets.

## Impact

- Files: `src/cli.rs`, review docs, code-review OpenSpec.
- APIs: review report JSON gains a stable `reason_code` field per escalation note.
- Testing: CLI report regression plus workspace checks.
