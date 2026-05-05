## Why

Changebot already follows FCIS/Tiger Style internally, and the adjacent `../tigerstyle/` repository now provides executable linting, JSON/SARIF output, policy registry material, rollout profiles, and human review templates. Operators need Changebot to surface those safety/style risks across configured repositories with the same bounded, forge-neutral artifact discipline used for review scheduling and the extraction radar.

This change adds a report-only Tiger Style quality radar capability. It treats `../tigerstyle/` as a reference/tool adapter source, not as a dependency of `changebot-core`. The shell invokes configured Tiger Style tooling, validates bounded findings, and lowers them into deterministic core-owned report models.

## What Changes

- **Tiger Style quality radar**: Add a scheduler-friendly workflow that analyzes explicitly configured repositories with Tiger Style checks and emits bounded findings, summaries, and dashboard artifacts.
- **Shell-side tool adapter**: Execute `cargo tigerstyle check --output-format json` or consume fixture-compatible NDJSON in `changebot-std`/CLI, never in `changebot-core`.
- **Core-owned normalized model**: Add bounded findings, lint metadata, rollout profile, artifact summaries, severity counts, and fail-closed validation.
- **Optional reasoning classification**: Allow bounded reasoning only after deterministic findings are filtered and summarized.
- **Extraction-radar join point**: Leave source mutation/commenting out of scope, but prepare a future join where duplicated code with repeated Tiger Style findings can be ranked as a higher-value extraction candidate.

## Capabilities

### New Capabilities

- `code-review.tigerstyle-quality-radar`: Report-only Tiger Style lint/policy evidence for configured repositories.
- `architecture.tigerstyle-adapter-boundary`: FCIS boundary for executing Tiger Style tooling in the shell and normalizing findings in core.
- `hermes-orchestration.tigerstyle-quality-reasoning`: Optional validated reasoning over bounded Tiger Style finding summaries.

### Modified Capabilities

- `code-review.scheduled-review-iteration`: Future scheduler runs may include Tiger Style dashboard counts in bounded rollups after this capability lands.

## Impact

- **Files**: Future implementation will touch `changebot-core`, `changebot-std`, CLI/reporting modules, fixtures, docs, and operator config.
- **APIs**: New normalized report/artifact models and CLI command or subcommand flags for quality radar inputs, scopes, profiles, and output directory.
- **Dependencies**: No direct `changebot-core` dependency on `../tigerstyle/`; shell may invoke an installed binary, `nix run path:../tigerstyle#cargo-tigerstyle`, or consume explicit fixture NDJSON.
- **Testing**: Verify strict OpenSpec, core bound/model tests, shell parser/adapter tests, CLI fixture smoke, no-mutation checks, and dashboard JSON shape.
