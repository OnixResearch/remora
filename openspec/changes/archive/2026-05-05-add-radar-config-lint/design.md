## Context

Recent dogfood found two operator-facing config pitfalls: stale Tiger Style policy fields/casing and confusion around radar external-analysis artifact/report paths. Sample and demo generators help with new configs, but operators still need a read-only linter for existing JSON files.

## Goals / Non-Goals

**Goals:**
- Validate existing radar pipeline config JSON by explicit kind and path.
- Reuse the same typed deserialization and bounds checks as execution paths where practical.
- Return bounded JSON diagnostics without running tools or writing state artifacts.

**Non-Goals:**
- Execute scanner/Tiger Style/external-analysis/radar stages.
- Probe filesystem existence for every referenced artifact.
- Infer config kind from filenames or ambient directories.
- Grant external evidence gate, mutation, or publication authority.

## Decisions

### 1. Explicit kind flag

**Choice:** `changebot config lint --kind <extraction-radar|tigerstyle-radar|external-analysis|radar-correlate> --input <json>`.
**Rationale:** Avoid ambiguous filename heuristics and keep cron invocation deterministic.
**Alternative:** Auto-detect by JSON keys; rejected because shape overlap can create confusing diagnostics.

### 2. Read-only semantic validation

**Choice:** deserialize into existing config structs and run existing non-empty/bounds/policy validators.
**Rationale:** Catches stale field names, enum casing, empty paths, and overbroad bounds before stage execution.
**Alternative:** JSON-schema-only validation; rejected because Rust validation is already the authority for runtime configs.

### 3. Bounded JSON report

**Choice:** lint returns `{command, mode, input_path, kind, status, diagnostic_count, diagnostics}` and exits nonzero on invalid config through the existing fail-closed error path.
**Rationale:** Operators and cron can consume success reports without scraping prose; invalid configs remain simple shell failures.

## Risks / Trade-offs

**Path existence expectations** → The linter validates config shape and bounds only; commands that read referenced artifacts remain responsible for missing artifact failures.

**Future config kinds** → Kind parsing is explicit and can be extended without changing existing behavior.
