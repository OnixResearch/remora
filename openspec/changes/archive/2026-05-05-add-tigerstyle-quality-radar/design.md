## Context

The Tiger Style repository provides two useful surfaces for Changebot:

1. Executable lint output from `cargo-tigerstyle`, especially NDJSON fields such as `lint`, `group`, `severity`, `file`, `line`, `column`, `message`, `suggestion`, `applicability`, `principle`, and `crate_name`.
2. Policy and review material: rollout profiles, `templates/dylint.toml`, standards/policies, and human checklist templates for bounds, assertions, resilience, concurrency, and performance.

Changebot should incorporate those surfaces as a quality radar capability while preserving its existing boundaries: deterministic no-IO core, effectful shell adapters, explicit bounds, operator-safe artifacts, no secrets, and no automatic source mutation in the first slice.

## Goals / Non-Goals

**Goals:**

- Add a bounded report-only Tiger Style quality radar workflow.
- Normalize Tiger Style findings into Changebot-owned core models.
- Support fixture-compatible NDJSON so tests do not require a live Dylint toolchain.
- Keep tool execution, filesystem traversal, Nix/cargo invocation, and raw output parsing in `changebot-std`/CLI.
- Emit scheduler/dashboard-friendly artifacts with stable counts by lint, group, severity, crate, path role, fixability, and rollout profile.
- Prepare, but not implement, a later join with extraction radar.

**Non-Goals:**

- Automatically applying fixes or editing source.
- Publishing forge comments in the first slice.
- Making `../tigerstyle/` a direct dependency of `changebot-core`.
- Treating every Tiger Style warning as a CI failure; gating policy remains explicit and operator-configured.
- Replacing human Tiger Style review templates with automated lints.

## Decisions

### 1. Shell-side Tiger Style adapter

**Choice:** The first implementation will add a shell adapter that either invokes configured Tiger Style tooling or reads explicit NDJSON fixtures, then validates and lowers findings into bounded observations.

**Rationale:** Running Cargo/Dylint/Nix is effectful and environment-sensitive. Fixture-compatible input keeps CI deterministic and lets core tests exercise validation without a live toolchain.

**Alternative:** Link directly to Tiger Style crates from core. Rejected because it couples product lifecycles and leaks toolchain/parser concerns into the deterministic core.

**Implementation:** Support an adapter contract shaped around versioned finding rows and runner metadata. The adapter reports command argv, exit status class, stdout/stderr bounds, tool version when available, and parsed finding counts without storing raw unbounded output in dashboard artifacts.

### 2. Core-owned normalized quality model

**Choice:** `changebot-core` will own `TigerstyleFinding`, `TigerstyleFindingSet`, `TigerstyleQualityReport`, and summary/ranking logic with explicit maximum counts, string lengths, path bounds, and stable enums for lint group, severity, fixability, and run status.

**Rationale:** Operators need stable report JSON and tests need deterministic behavior independent of Dylint output drift.

**Alternative:** Pass through cargo-tigerstyle JSON unchanged. Rejected because raw tool output is not bounded by Changebot's operator artifact policy and cannot support stable dashboard joins.

### 3. Report-only artifacts first

**Choice:** The first implementation emits artifacts only:

- `tigerstyle-radar-input.json`
- `tigerstyle-findings.json`
- `tigerstyle-report.json`
- `tigerstyle-dashboard.json`
- optional `tigerstyle-reasoning-requests.json`
- optional `tigerstyle-reasoning-report.json`

**Rationale:** This mirrors Changebot's review/extraction artifact pattern and gives operators durable evidence before comments, gates, or autofixes are introduced.

### 4. Explicit rollout profiles

**Choice:** The workflow will model rollout profile names such as `smoke`, `boundary-first`, `inventory-only`, and `hard-gate` as validated operator inputs, but the first slice will only report whether findings violate configured thresholds; it will not silently hard-fail unless policy says so.

**Rationale:** Large legacy workspaces need staged adoption. A report-only path avoids broad suppressions and accidental CI breakage.

### 5. Optional bounded reasoning after deterministic summarization

**Choice:** Reasoning receives only bounded summary rows and selected finding metadata, not raw stderr, raw source files, or unbounded snippets. Responses classify risk or remediation priority through typed schemas.

**Rationale:** Tiger Style has many judgment-heavy rules and human-process templates. Reasoning can help classify where human review is required, but only after deterministic bounds and schemas constrain the inputs.

### 6. Future extraction-radar join remains separate

**Choice:** This change records a join seam but does not implement extraction-radar coupling. A future slice can rank clone clusters higher when the same duplicated helper carries repeated Tiger Style findings.

**Rationale:** Keeping the first Tiger Style capability independently useful avoids conflating clone detection with quality policy execution.

## Risks / Trade-offs

**Toolchain noise** → Mitigate with fixture input, backend-unavailable statuses, explicit runner metadata, and no-mutation behavior.

**Finding volume** → Mitigate with max findings, max per-file/per-lint aggregates, truncation markers, and stable overflow errors.

**Policy confusion** → Mitigate by separating report severity from configured gate/fail-on thresholds and by exposing rollout profile in artifacts.

**Secret/path leakage** → Mitigate with workspace-relative paths, bounded strings, no environment dumps, no raw provider payloads, and redacted command metadata.

**False positives / staged adoption** → Mitigate with inventory-only profiles, explicit suppressions-as-findings, and optional human-review classification.

## Validation Plan

- Validate OpenSpec strictly for this change.
- Add core unit tests for bounds, enum parsing, aggregation, truncation/fail-closed behavior, and dashboard summaries.
- Add std-shell tests for valid NDJSON, malformed JSON, unknown lint/group values, oversized stdout/stderr, unavailable tool behavior, and nonzero tool statuses.
- Add CLI fixture smoke over a tiny Rust workspace with deterministic Tiger Style fixture findings.
- Add no-mutation checks showing radar runs do not edit source files or write outside the explicit output directory.
- Run focused package tests, workspace check, clippy, nextest when applicable, `git diff --check`, and OpenSpec validation before task completion.
