## Why

Operators now have schedule rollups and summarize output, but cron wiring still requires reading several scattered policy paragraphs. A small repo-local example should show the safe command order, artifact paths, and failure behavior without encouraging dashboards to scan child run directories.

## What Changes

- Add an operator-facing cron example for `review-schedule` followed by `review-schedule summarize --format text`.
- Document expected stable artifacts and fail-closed behavior.
- Keep the example token-neutral and path-bounded.

## Out of Scope

- Installing an actual system cron job.
- Adding scheduler daemons or provider credentials.
- Changing runtime behavior.

## Verification

- Validate OpenSpec change and canonical specs.
- Run docs/code formatting checks and relevant cargo checks.
