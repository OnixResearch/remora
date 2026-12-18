## Context

`ConfigLintDiagnostic` already carries `code`, `severity`, `field`, optional artifact `path`, and bounded message text. `PipelineLintReport` and `PipelineRunReport` aggregate those diagnostics across stages. CI operators now have JSON receipts, JUnit pass/fail, and compact summaries, but SARIF viewers require a SARIF log shape with rules, results, locations, and levels.

## Decisions

### 1. Read-only receipt adapter

**Choice:** Implement `pipeline sarif --input <report.json> [--output <report.sarif>]` as a read-only adapter over Changebot JSON receipts.

**Rationale:** Keeps JSON receipts authoritative and avoids changing execution/gate behavior.

**Rejected:** Add `--sarif-output` to `pipeline run` immediately. That would couple export shape to execution paths and complicate partial failure handling; the read-only adapter can be chained in CI after any receipt is written.

### 2. Report detection by command field

**Choice:** Parse the input as JSON first, inspect `command`, then deserialize to one of `config lint`, `pipeline lint`, or `pipeline run` report structs.

**Rationale:** Existing receipts already include a stable command discriminator. Unsupported reports fail closed.

### 3. Minimal bounded SARIF 2.1.0

**Choice:** Emit SARIF version `2.1.0` with one run/tool, `driver.rules` keyed by diagnostic `code`, and `results` for every diagnostic. Map diagnostic severities to SARIF levels: `error -> error`, `warning -> warning`, `info|note -> note`, all other nonempty severities -> warning.

**Rationale:** This is sufficient for GitHub/GitLab-style SARIF ingestion while preserving existing Changebot diagnostic authority.

### 4. Location mapping

**Choice:** Prefer diagnostic `path` as `artifactLocation.uri`; otherwise use the source receipt path. Include `field` as a property rather than inventing line numbers.

**Rationale:** Current diagnostics are artifact/config scoped and do not carry exact source regions. SARIF permits file-level locations without line regions.

## Risks / Mitigations

- **SARIF viewer quirks:** Use conservative SARIF 2.1.0 fields only.
- **Over-reporting aggregate diagnostics:** Preserve all diagnostics from the authoritative receipt, but bound rule/result counts through existing receipt bounds and serialization limits.
- **Unsupported receipt shapes:** Fail closed with an `InvalidPolicy` error and do not synthesize results.
