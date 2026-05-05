## Why

Real captured Vericoder trajectory dogfood still requires operators to hand-write the normalized `changebot.external-analysis.v1` wrapper. That is error-prone and keeps the most useful external-tool adapter path dependent on copied JSON snippets.

## What Changes

- Add a bounded `changebot external-analysis wrap-vericoder` helper that reads an explicit captured Vericoder trajectory record and writes a validated Changebot external-analysis artifact.
- Preserve the current adapter boundary: the helper reads a captured artifact only, does not invoke Vericoder, does not mutate repositories, and does not grant gate/comment/branch authority.
- Let operators provide the few correlation fields the raw trajectory cannot know, such as repository id and optional selected-text digest override.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: Adds a scheduler/operator-friendly wrapper command for captured Vericoder trajectory records.

## Impact

- **Files**: CLI implementation/tests and operator docs.
- **APIs**: New CLI subcommand under `external-analysis`; normalized artifact schema remains unchanged.
- **Dependencies**: No runtime coupling to Vericoder crates or binaries.
- **Testing**: Unit/CLI tests, live smoke against the captured Vericoder record, OpenSpec validation, and Rust checks.
