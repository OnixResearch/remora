## Context

The extraction radar and Tiger Style quality radar are complete, report-only workflows with fixed artifacts. The former produces duplicate/similar-code candidates; the latter produces bounded findings and dashboards. The archived Tiger Style spec intentionally left an extraction-join seam: repeated Tiger Style findings on duplicated code may become ranking evidence without forcing either radar to require the other.

## Goals / Non-Goals

**Goals:**

- Join existing extraction and Tiger Style artifacts using bounded deterministic evidence.
- Raise extraction priority when duplicate clusters contain repeated quality findings, especially repeated lint/group/severity patterns across repositories.
- Preserve no-mutation/report-only behavior and operator-safe artifacts.
- Keep artifact parsing, filesystem access, and optional reasoning execution in the shell.

**Non-Goals:**

- No automatic source rewrites, helper extraction, cargo fixes, suppressions, branches, or forge publication.
- No direct dependency from `changebot-core` to scanner tools, `../tigerstyle/`, or raw artifact files.
- No requirement that extraction radar and Tiger Style radar run in the same process or at the same time.
- No unbounded source snippets, raw stdout/stderr, raw scanner payloads, credentials, or absolute private paths in reports or reasoning requests.

## Decisions

### 1. Artifact-to-core boundary

**Choice:** `changebot-std`/CLI reads `extraction-report.json` or `extraction-candidates.json` plus `tigerstyle-findings.json` or `tigerstyle-report.json`, validates schema versions and bounds, and lowers them into core-owned observations.

**Rationale:** Existing radars already own scanner/tool normalization. Correlation should compose their stable artifacts rather than invoking scanners again.

**Alternative:** Re-run scanners inside correlation. Rejected because it would duplicate shell effects, create inconsistent timestamps, and weaken reproducibility.

### 2. Span overlap is deterministic and bounded

**Choice:** The core computes overlap by repository id/name, workspace-relative path, and bounded line ranges. Findings with no usable location become aggregate-only quality context, not direct span hits.

**Rationale:** This makes prioritization explainable and testable while avoiding raw source parsing in core.

**Alternative:** Semantic fuzzy matching across source text. Rejected for the first slice because it requires unbounded text access and unclear determinism.

### 3. Quality-weighted ranking is additive and auditable

**Choice:** Correlation adds bounded quality evidence to extraction candidate ranking rather than replacing the extraction score. Reports include score components and overlap reason codes.

**Rationale:** Operators need to see whether a candidate is high value because it is broadly duplicated, quality-risk-heavy, or both.

**Alternative:** A single opaque score. Rejected because it is hard to audit and hard to keep stable across schema changes.

### 4. Optional reasoning remains advisory

**Choice:** Reasoning receives only top correlated candidate metadata, score components, finding summaries, and explicit response schema; deterministic ranking and threshold status remain authoritative.

**Rationale:** This follows existing extraction/Tiger Style reasoning seams and keeps provider output fail-closed.

## Risks / Trade-offs

- **Artifact version drift**: mitigate with explicit schema-version checks and structured diagnostics.
- **Path mismatch between radars**: mitigate with normalized repository references, workspace-relative paths, and unmatched-artifact diagnostics.
- **Over-prioritizing noisy lints**: mitigate with explicit policy weights, severity/group caps, and bounded per-candidate finding counts.
- **Cron dashboard ambiguity**: mitigate with fixed source artifact paths, run ids/timestamps when available, and missing/stale artifact statuses.

## Validation Plan

- Core tests for exact overlap, no overlap, boundary-line overlap, stable tie-breaking, duplicate IDs, too many findings, too many overlaps, and quality score caps.
- Std tests for valid artifact pairs, missing files, schema mismatch, malformed JSON, oversized artifacts, stale run metadata, and no secret/raw-payload preservation.
- CLI smoke with fixture extraction and Tiger Style artifacts that writes only state-dir correlation artifacts and proves scanned repositories are unchanged.
- Reasoning dry-run/execute validation tests mirroring existing typed response seams.
