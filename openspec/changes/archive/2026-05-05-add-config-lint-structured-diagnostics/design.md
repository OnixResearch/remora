## Context

Config lint currently returns an OK report on success and returns typed errors on failure. That preserves fail-closed behavior, but automation cannot reliably route mismatches by artifact role or field without parsing display strings.

## Goals

- Persist bounded JSON diagnostics for failures while preserving nonzero exit/fail-closed behavior.
- Give every diagnostic stable `code`, `field`, `artifact_role`, optional `path`, and human `message` values.
- Keep the implementation local to the CLI shell boundary; no core/runtime pipeline authority changes.

## Non-Goals

- Do not make invalid lint runs exit zero.
- Do not introduce multi-diagnostic recovery that keeps reading unrelated paths after a fatal invalid config.
- Do not add provider/reasoning/scanner execution.

## Decisions

### Report output on failure

**Choice:** add `--output <report.json>` to `config lint` and write the report before returning the original error.

**Rationale:** this preserves existing fail-closed CLI behavior while giving operators a stable JSON artifact for routing.

### Local diagnostic classification

**Choice:** classify existing typed errors and artifact-envelope failures into stable codes in `src/cli.rs`.

**Rationale:** the CLI already knows selected kind and artifact roles; core error variants stay generic and no_std-compatible.

## Validation

Use generated radar-demo fixtures, then intentionally swap radar-correlate paths to produce a structured `artifact_kind_mismatch` diagnostic with field and artifact role evidence.
