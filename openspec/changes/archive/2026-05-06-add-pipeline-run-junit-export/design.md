## Context

`pipeline run` already produces structured JSON receipts and per-stage report paths. CI systems can ingest JUnit XML artifacts natively, so a small export seam improves operator visibility without introducing a new trust boundary.

## Decisions

1. **JSON remains authoritative.** The JUnit file is derived from `PipelineRunReport` after the same validation/execution path.
2. **Explicit output path.** `--junit-output <report.xml>` is opt-in and never inferred from `--output`.
3. **One testcase per stage.** Each manifest stage maps to a testcase named by kind and config path. `ok` is pass, `skipped` is skipped, and any other status is failure.
4. **Aggregate suite status.** The testsuite records test/failure/skipped counts plus manifest path and command properties for CI dashboards.
5. **Bounded escaping only.** XML text/attribute content is escaped locally; no external XML writer dependency is needed for this small, deterministic artifact.

## Risks

- CI consumers may expect dialect-specific fields. Mitigation: emit conservative JUnit-compatible `testsuite/testcase/failure/skipped/properties` XML and keep JSON receipt linked separately.
- Error paths may fail before a report exists. Mitigation: write JUnit on errors only when the pipeline path already produced a bounded report.
