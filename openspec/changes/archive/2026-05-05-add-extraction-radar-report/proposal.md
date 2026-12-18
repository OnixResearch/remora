## Why

Changebot can already review individual change requests and scheduled review queues, but it does not surface cross-repository duplication or repeated implementation patterns that should become shared crates, helpers, fixtures, or documented conventions. Generic clone detectors such as `jscpd`, `similarity-rs`, `code-dupes`, and Vericoder's radar/planning work can find syntactic similarity, but operators need bounded, forge-neutral, policy-ranked extraction candidates rather than raw scanner output.

This change introduces an extraction-radar report lane for multi-repository duplicate/similar-code analysis. The first version should be report-only and no-mutation: normalize scanner output, filter generated/vendor noise, rank candidates, optionally prepare bounded reasoning requests, and persist scheduler-friendly artifacts.

## What Changes

- **Extraction radar workflow**: add a new report-only workflow for bounded duplicate/similar-code clusters across configured repositories.
- **Scanner boundary**: treat external scanners and any reused Vericoder radar/planning code as shell-side adapters that produce normalized observations for `changebot-core`.
- **Candidate model**: define bounded core-owned extraction candidate/report data with repository spread, code regions, similarity evidence, exclusion reasons, and suitability ranking.
- **Reasoning bridge**: optionally ask the configured neutral reasoning CLI to classify high-value candidates as shared-library, test-fixture, pattern-doc, keep-separate, or human-review cases.
- **Artifacts**: persist fixed JSON artifacts for input, normalized candidates, optional reasoning requests/results, final report, and dashboard summary.

## Capabilities

### New Capabilities
- `code-review.extraction-radar`: scheduler-friendly report-only detection and ranking of cross-repository extraction candidates.
- `hermes-orchestration.extraction-radar-reasoning`: optional validated reasoning over bounded extraction candidates.
- `architecture.static-analysis-adapter-boundary`: shell-side static-analysis/clone-scanner adapters feeding bounded core models.

### Modified Capabilities
- `architecture.workflow-model`: recognizes extraction radar as a bounded analysis workflow alongside dependency updates, code review, and CI triage.

## Impact

- **Files**: expected implementation touches `changebot-core` models/planning, `changebot-std` scanner adapters/config validation, the root CLI, operator docs, and tests/fixtures.
- **APIs**: adds report-only CLI surface such as `changebot extraction-radar --config <json> --state-dir <dir>`; no forge publication or source rewrite is in scope for the first slice.
- **Dependencies**: first implementation may shell out to an explicitly configured scanner (`jscpd` or Rust-native equivalent). Vendored Vericoder code, if reused, must be imported intentionally behind std-shell/core-model boundaries rather than copied ad hoc.
- **Testing**: use tiny multi-repo fixtures with duplicated Rust helpers, generated/vendor exclusions, over-limit scanner output, malformed scanner JSON, optional reasoning dry-run, and no-mutation assertions.

## Out of Scope

- Automatically extracting code into a shared crate.
- Publishing comments to forges from radar findings.
- Running unbounded scanners over ambient repository roots.
- Trusting scanner or reasoning output without Rust validation.
- Making Vericoder a required runtime dependency of `changebot-core`.
