## Phase 1: CLI discovery

- [x] [serial] Add a read-only pipeline contract discovery DTO and command dispatch/help text.
- [x] [depends:cli-discovery] Emit bounded JSON with Nickel path, schema version, export command, and Nickel-only authority metadata.

## Phase 2: Drift checks and docs

- [x] [parallel] Add CLI tests for successful discovery and argument rejection.
- [x] [parallel] Extend the Nickel pipeline check to compare discovery output against the exported manifest.
- [x] [parallel] Document dashboard consumption and the no-parallel-schema boundary.
- [x] [depends:checks] Run focused CLI tests, `scripts/check-nickel-pipeline-configs.sh`, OpenSpec validation, and diff checks.
