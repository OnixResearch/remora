## Context

`review-schedule` writes bounded schedule report, rollup, and index artifacts. `review-schedule summarize` reads the index plus latest rollup. Operators need a simple, copyable sequence that preserves those boundaries.

## Decision

Document the example in `docs/operator-policy.md` and add a dedicated Markdown example under `docs/examples/`.

The example uses `set -eu`, explicit config/state paths, `--execute` for the schedule run, and `--format text` for the immediate cron summary. It names the stable artifacts and states that nonzero exits should alert with the command stderr/stdout plus state dir path; dashboards should read the index/summarize output rather than scan `runs/`.

## Risks

- Shell examples can imply secret handling. The example uses only config paths and token environment names, never token values.
- Examples can drift. Keep the documented artifact names aligned with CLI tests and policy docs.
