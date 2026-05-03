## Context

`changebot hermes` executes one serialized `HermesRequest`. `changebot orchestrate` currently writes fixed scan/plan/apply/publish artifacts but does not materialize or execute `AskHermes` effects.

## Decisions

### 1. Fixed scheduler artifacts

**Choice:** Orchestration writes `hermes-requests.json` when plan effects contain `AskHermes`, and writes `hermes-report.json` when `--hermes-dry-run` or `--hermes-execute` is supplied.

**Rationale:** Fixed names keep Hermes cron/simple services deterministic and avoid stdout scraping.

### 2. Explicit opt-in execution

**Choice:** `--hermes-dry-run` validates extracted requests without invoking Hermes. `--hermes-execute` invokes the same bounded `HermesCliClient` used by `changebot hermes`. At most one mode can be supplied.

**Rationale:** Model calls are external side effects and must be explicit. Dry-run remains safe for routine cron validation.

### 3. No core mutation

**Choice:** Extraction and execution live in CLI/std shell code. Core keeps emitting `Effect::AskHermes` data.

**Rationale:** Preserves FCIS/no_std boundary and existing typed response validation.

## Risks / Trade-offs

- Hermes responses do not yet feed back into second-pass planning. Mitigation: persist validated typed responses first; downstream consumers can use stable artifacts in a later slice.
- `--hermes-execute` can be expensive or provider-dependent. Mitigation: require explicit flag and keep dry-run as the tested safe path.
