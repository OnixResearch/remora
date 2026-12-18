# Add review schedule summary threshold policy

## Why
Operators can already pass `review-schedule summarize --fail-on ...`, but cron wrappers still need to duplicate policy. Changebot should allow bounded schedule summary gate defaults in operator/Nickel config while preserving explicit CLI override behavior.

## What
- Add schedule-level default summary fail-on selectors exported from Nickel and revalidated by Rust.
- Allow `review-schedule summarize --config <operator-config.json>` to use configured defaults when no `--fail-on` is supplied.
- Keep explicit CLI `--fail-on` selectors as the override.
- Document cron usage and fail-closed validation.
