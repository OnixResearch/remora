## Context

`review-schedule summarize` already reads only `review-schedule-index.json` and the latest rollup and emits bounded JSON/text summaries. The rollup carries stable `failure_code_counts`.

## Decisions

- Add a shell-only threshold evaluator; core remains unchanged.
- Use one comma-separated `--fail-on` option to fit the existing bounded CLI option parser.
- Supported selectors: `failed`, `config_error`, `lock_contention`, `provider_failure`, `child_review_failure`, `other`.
- When any selector matches the summary, return a nonzero CLI error with only stable selector/code text.

## Risks

- Returning an error means stdout summary is not emitted by the current main entrypoint. This is acceptable because the feature is explicitly an exit-code gate; operators that need a summary artifact should read the fixed JSON files.
