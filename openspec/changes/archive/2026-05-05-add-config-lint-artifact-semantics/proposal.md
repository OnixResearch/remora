## Why

Recent radar pipeline dogfood found that syntactically valid configs can still point at the wrong handoff artifact: for example using a normalized external-analysis artifact where a correlation report is expected, or wiring a missing/stale output path. Operators need a read-only preflight that catches path and artifact-kind mismatches before running any pipeline stage.

## What Changes

- Extend `changebot config lint` beyond typed config deserialization to validate referenced artifact paths and expected artifact kind/schema when the selected config kind depends on existing artifacts.
- Keep lint strictly read-only: it may read explicit config/artifact paths, but must not run scanners, Tiger Style, external tools, reasoning backends, radar correlation, forge providers, or mutate repositories.
- Preserve the existing bounded JSON success report and fail-closed typed error path for invalid or mismatched artifacts.

## Impact

- **CLI:** `changebot config lint --kind <kind> --input <config.json>` catches missing paths and artifact-kind mismatches earlier.
- **Docs:** README/operator policy clarify semantic lint checks and no-side-effect guarantees.
- **Testing:** Unit/live fixture tests cover valid generated pipeline configs and deliberately mismatched artifact kinds.
