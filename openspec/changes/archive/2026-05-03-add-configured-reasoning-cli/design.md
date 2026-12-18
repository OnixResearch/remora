## Context

Reasoning execution already uses `HermesCliConfig` with a data-driven command template. CLI flags can choose preset profiles, but `OperatorConfig` has no persisted default, so cron config cannot choose Clankers without extra flags.

## Decisions

1. Add a top-level `reasoning` operator policy.
   - Rationale: dependency update orchestration and review orchestration both use the same external reasoning effect boundary.
   - Rejected: per-schedule-only config, because non-scheduled `orchestrate` and `hermes` should share the same default.

2. Keep config profile-based rather than arbitrary argv.
   - Rationale: presets preserve bounded template validation and avoid persisting ambient shell snippets.
   - Implementation: Rust accepts `cli`, `binary`, optional `model`, `provider`, `toolsets`, and optional bounded timeout/stdout/stderr overrides.

3. Let command-line flags override config.
   - Rationale: one-off debugging should not require editing Nickel or exported JSON.

## Risks

- Misconfigured binaries could point at an unexpected executable. Mitigation: non-empty and bounded string validation; no credentials in config; typed JSON output still required.
