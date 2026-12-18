## Why

Extraction radar now ranks duplicated or similar-code clusters, and Tiger Style quality radar now reports repeated policy findings. Operators need a joined view that highlights duplicated code where the same quality risks repeat across repositories, because those clusters are often higher-value extraction candidates than duplicates with no safety/style signal.

This change adds a report-only correlation workflow that consumes the existing bounded radar artifacts, computes deterministic overlap evidence, and emits operator-safe prioritized extraction candidates. It preserves the existing FCIS boundary: artifact reading and filesystem work stay in `changebot-std`/CLI, while `changebot-core` owns bounded correlation models and ranking.

## What Changes

- **Radar correlation workflow**: Add a scheduler-friendly report-only workflow that joins extraction candidates with Tiger Style findings by repository, workspace-relative file, and bounded line-span overlap.
- **Core correlation model**: Add deterministic bounded overlap evidence, quality-weighted extraction scores, stable tie-breaking, and structured diagnostics for missing/stale/malformed source artifacts.
- **Fixed artifacts**: Emit correlation input, overlap evidence, prioritized report, and dashboard JSON under an explicit state directory.
- **Optional advisory reasoning**: Allow bounded reasoning over top correlated candidates only after deterministic correlation and ranking are complete.

## Capabilities

### New Capabilities

- `code-review.radar-correlation`: Report-only correlation between extraction-radar duplicate clusters and Tiger Style quality findings.
- `architecture.radar-correlation-boundary`: FCIS boundary for reading source radar artifacts in the shell and passing bounded validated observations into core.
- `hermes-orchestration.radar-correlation-reasoning`: Optional validated reasoning over bounded correlated candidate summaries.

### Modified Capabilities

- `code-review.extraction-radar`: Ranking may incorporate bounded quality-correlation evidence produced by the join workflow.
- `code-review.tigerstyle-quality-radar`: Tiger Style findings may be consumed by the join workflow without making Tiger Style radar depend on extraction radar.

## Impact

- **Files**: Future implementation will touch `changebot-core`, `changebot-std`, root CLI, tests/fixtures, README, and operator policy docs.
- **APIs**: New normalized correlation report/dashboard models and a CLI command such as `changebot radar-correlate --config <json> --state-dir <dir>`.
- **Dependencies**: No new direct scanner dependency in `changebot-core`; the workflow consumes existing artifact schemas or shell-validated fixture inputs.
- **Testing**: Verify strict OpenSpec, core ranking/overlap tests, shell artifact parser tests, CLI no-mutation smoke, optional reasoning validation, docs, and `git diff --check`.
