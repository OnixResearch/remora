## Context

`pipeline lint` validates a Nickel-exported manifest and per-kind configs in dependency order. The shell dogfood script still orchestrates stage execution manually.

## Decisions

### Manifest remains the execution boundary

**Choice:** `pipeline run` reads the same `changebot.nickel-pipeline.v1` manifest and explicit `config_exports` as `pipeline lint`.

**Rationale:** Operators should validate and execute the same artifact without ambient path inference.

### Lint-first execution

**Choice:** `pipeline run` MUST run the same aggregate lint path before invoking any stage.

**Rationale:** Config and handoff mistakes should fail before scanner/import/correlation side effects.

### Bounded dry-run reasoning

**Choice:** Reasoning-capable stages run with `--hermes-dry-run`; direct reasoning execute and forge/repo mutation are out of scope.

**Rationale:** This keeps the first manifest runner scheduler-safe while still exercising the end-to-end artifact pipeline.

### Stage state directories are derived deterministically

**Choice:** The runner uses manifest `state_dir` plus fixed stage subdirectories (`extraction`, `tigerstyle`, `external`, `radar`).

**Rationale:** The current manifest already names config paths and state root. Fixed directories match generated configs and existing dogfood artifacts without adding another source of truth.

## Risks

- A hand-authored manifest may point configs at real scanners instead of fixtures. Mitigation: `pipeline run` is explicit and lint-first; it does not invoke Nickel or forge/reasoning execute.
- Errors after partial execution may leave stage artifacts. Mitigation: aggregate reports include completed stage receipts and fail closed on first stage error.
