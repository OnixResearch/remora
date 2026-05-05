## Context

Vericoder MVP already has a useful static-analysis/radar pattern: effectful adapters collect candidate evidence, normalize it into core-owned structures, preserve no-mutation planning boundaries, write deterministic JSON artifacts, and only later allow oracle-backed rewrites. Changebot should borrow that shape for cross-repository clone/extraction analysis while preserving Changebot's forge-neutral automation, bounded scheduler artifacts, and validated reasoning seams.

The extraction-radar lane is broader than Vericoder's first-loop Rust guard extraction. It should accept multi-language clone clusters from scanners, rank them by operational value, and produce extraction recommendations. It must not rewrite code or assume similarity implies shared semantics.

## Goals / Non-Goals

**Goals:**
- Add a bounded report-only extraction-radar workflow.
- Normalize external scanner output into deterministic core-owned candidate models.
- Preserve FCIS: scanner execution, filesystem traversal, and tool invocation stay in `changebot-std`/CLI.
- Reuse Vericoder concepts where appropriate: normalized spans, selected-text digests, no-mutation planning evidence, artifact validation, backend provenance, and semantic risk classification.
- Emit scheduler/dashboard-friendly artifacts suitable for cron and later review integration.

**Non-Goals:**
- Automatic code extraction or source mutation.
- Proving semantic equivalence of an extraction.
- Depending on Vericoder as a live subsystem.
- Publishing forge comments in the first slice.
- Scanning unconfigured repositories or provider-discovered code without explicit operator policy.

## Decisions

### 1. Shell-side scanner adapter first

**Choice:** Start with a std-shell scanner adapter that can consume one explicitly configured scanner output shape, preferably `jscpd` JSON or a fixture-compatible normalized JSON, then lower it into Changebot-owned observations.

**Rationale:** Existing clone tools are useful but noisy. Keeping scanners outside core lets operators pick tools and keeps `changebot-core` deterministic and testable.

**Alternative:** Embed `polydup-core` or Tree-sitter scanning directly in core. Rejected for the first slice because parser/toolchain dependencies and filesystem traversal are effectful and would violate the core boundary.

**Implementation:** Add `ScannerObservation`, `CloneClusterObservation`, and validation/lowering functions in `changebot-std`; add bounded `ExtractionCandidate` and `ExtractionRadarReport` models/planning in `changebot-core`.

### 2. Vericoder code is a seed/reference, not a dependency shortcut

**Choice:** Inspect `../vericoder-mvp` for reusable patterns and, if code is copied or ported, keep only small boundary-safe model/validation ideas with attribution in implementation notes/tests. Do not add a direct dependency from Changebot core to Vericoder.

**Rationale:** Vericoder's radar/planning work is proof/extraction focused; Changebot's lane is operator/report focused. The shared value is the deterministic artifact/no-mutation boundary, not the full subsystem.

**Alternative:** Import Vericoder crates directly. Rejected unless a later OpenSpec proves a stable shared crate boundary, because it would couple separate product lifecycles.

### 3. Ranking before reasoning

**Choice:** Deterministic ranking and filtering happens before any reasoning request. Reasoning receives only bounded high-value candidates and returns schema-validated classifications.

**Rationale:** This avoids spending reasoning budget on generated/vendor clones and prevents an LLM from deciding over unbounded source snippets.

**Implementation:** Core ranking should consider repo count, duplicated lines/tokens, language, path role, generated/vendor exclusion hints, snippet digests, churn hints when available, and whether files cross a plausible library boundary.

### 4. Report-only artifacts

**Choice:** The first implementation emits artifacts only:
- `extraction-radar-input.json`
- `extraction-candidates.json`
- `extraction-reasoning-requests.json` when reasoning is requested
- `extraction-reasoning-report.json` when reasoning is executed or dry-run validated
- `extraction-report.json`
- `extraction-dashboard.json`

**Rationale:** Operators need durable evidence before Changebot starts commenting or proposing mutations.

## Risks / Trade-offs

**Clone noise** → Mitigate with generated/vendor/test-fixture filters, minimum size/similarity thresholds, and deterministic ranking.

**Accidental abstraction** → Mitigate by classifying candidates as shared-library, test-fixture, pattern-doc, keep-separate, or human-review rather than claiming all clones should be extracted.

**Secret/path leakage** → Mitigate with workspace-relative paths, bounded snippets or digests, redaction, and no raw scanner payloads in dashboard artifacts.

**Tool availability** → Mitigate with structured backend-unavailable errors and token-free dry-run fixtures.

**Cross-product coupling** → Treat Vericoder as a reference/seed corpus and later extraction candidate, not a mandatory dependency.

## Validation Plan

- Validate OpenSpec strictly for this change.
- Add core tests for candidate bounds, ranking, exclusion, and classification validation.
- Add std-shell tests for scanner JSON parsing, malformed scanner output, unavailable scanner behavior, and generated/vendor exclusion.
- Add CLI fixture smoke with two tiny repositories containing duplicated Rust helpers and a generated file that is excluded.
- Add no-mutation assertions showing source files are unchanged after radar runs.
- Run focused package tests, workspace check, clippy, `git diff --check`, and OpenSpec validation before task completion.
