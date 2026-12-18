## Context

Current Changebot documentation and specs mention multiple specialized tool seams, but each is still shaped around its immediate feature: extraction radar scanner input, Tiger Style quality radar, and reasoning CLI execution. `../vericoder-mvp/` is documented as a source of boundary-safe concepts, but there is no common adapter/evidence model that lets Changebot consume Vericoder-style proof/trajectory/span artifacts alongside other tools.

## Goals / Non-Goals

Goals:
- Keep `changebot-core` deterministic and runtime-independent.
- Normalize external tool outputs into bounded core-owned observations.
- Preserve provenance and no-mutation evidence for operator audit.
- Make Vericoder integration possible through artifact adapters first.
- Reuse the same shape for fixture-based tests and real tool output.

Non-goals:
- Running arbitrary tool commands from core.
- Depending on Vericoder, Tiger Style, jscpd, or scanner crates in core.
- Accepting unbounded raw snippets, raw stdout/stderr, or credentials.
- Applying fixes or publishing comments based solely on imported tool observations.

## Decisions

### 1. Neutral external analysis artifact model

**Choice:** Introduce a schema-versioned artifact envelope, tentatively `changebot.external-analysis.v1`, with `tool_kind`, `tool_version`, `backend_provenance`, `source_artifact_refs`, `workspace_root_digest`, normalized observations, diagnostics, and no-mutation evidence.

**Rationale:** A common envelope lets the shell ingest Vericoder, Tiger Style, clone scanners, and future static-analysis tools without every workflow inventing its own provenance and bounds model.

**Rejected:** Directly parse each tool's raw native JSON inside workflow code. That repeats validation rules and makes correlation harder.

### 2. Shell-side adapter registry

**Choice:** Tool-specific execution/parsing belongs in `changebot-std` or CLI adapters selected by explicit config. Core receives only normalized observations plus bounded metadata.

**Rationale:** This matches FCIS/Tiger Style and existing reasoning CLI patterns.

**Rejected:** A plugin system in core or dynamic shell snippets. Both would weaken deterministic validation and operator auditability.

### 3. Vericoder as artifact/evidence source first

**Choice:** The first Vericoder path should accept already-captured Vericoder MVP artifacts or a narrowly configured CLI output, then lower them into external-analysis observations such as normalized code spans, selected-text digests, proof/trajectory ids, oracle status, and confidence/diagnostics.

**Rationale:** This incorporates the useful Vericoder tool surface while avoiding runtime coupling and accidental trust in proof claims.

**Rejected:** Importing Vericoder runtime crates or treating Vericoder proof success as sufficient authorization for Changebot mutation.

### 4. Report-only until a later policy change

**Choice:** Imported external-analysis observations can contribute to reports, dashboards, correlations, and optional reasoning requests, but MUST NOT directly apply rewrites, publish comments, or change gate status unless a later OpenSpec defines that policy.

**Rationale:** This keeps the first integration safe and dogfoodable.

## Risks / Trade-offs

- **Over-general schema:** Mitigate by starting with the fields required by current tools and preserving `tool_kind`-specific observation variants.
- **False trust in tool claims:** Require source artifact references, digests, bounded diagnostics, and explicit no-mutation evidence; treat claims as observations, not authority.
- **Adapter drift:** Add fixture compatibility tests and invalid-path tests for every supported tool kind.
- **Operator confusion:** Emit deterministic reports listing accepted, rejected, truncated, and unsupported observations with reason codes.

## Validation Plan

- `openspec validate add-external-analysis-tool-adapters --strict` for the spec package.
- Future implementation: `cargo fmt`, focused core/std/CLI tests, workspace check/clippy/nextest, live fixture smoke for Vericoder-like artifacts, `git diff --check`, and `nix flake check -L` before archive.
