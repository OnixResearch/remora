## Why

Manifest-driven pipeline runs now emit bounded JSON receipts, but CI systems commonly surface test-style XML more readily than custom JSON. Operators need a deterministic export that turns stage/run status into CI-visible pass/fail/skipped evidence without parsing prose or relaxing the JSON receipt boundary.

## What Changes

- Add an explicit `changebot pipeline run --junit-output <report.xml>` option.
- Export one bounded JUnit XML testsuite from the same `PipelineRunReport` used for JSON/stdout.
- Preserve JSON as the source receipt; XML is a derived CI adapter artifact only.
- Write failure XML when a bounded pipeline run report exists on error.

## Scope

In scope: pipeline-run JUnit export, tests, docs, and dogfood coverage.

Out of scope: SARIF, dashboard ingestion APIs, provider uploads, and changing stage execution semantics.

## Verification

Run focused pipeline-run tests, Nickel pipeline dogfood, strict OpenSpec validation, workspace Rust checks/clippy/nextest, `nix flake check -L`, and whitespace checks.
