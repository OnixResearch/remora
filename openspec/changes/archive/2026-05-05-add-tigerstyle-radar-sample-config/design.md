## Context

`tigerstyle-radar` currently requires a JSON config containing exact Rust serde enum variants and field names. Recent dogfood found operator-facing docs had drifted from the accepted shape, causing fail-closed config parsing before any useful pipeline work.

## Goals / Non-Goals

**Goals:**
- Generate a valid conservative `TigerstyleRadarConfigFile` from explicit operator inputs.
- Mirror the established `radar-correlate sample` behavior: stdout emits config JSON, `--output` writes config and emits a small report.
- Validate generated policy and bounds before returning.
- Avoid reading repository contents, reading fixtures, invoking Tiger Style, or discovering ambient credentials/remotes.

**Non-Goals:**
- No Tiger Style execution from the sample command.
- No inference of repository id, crate names, policy from source files, or scanner availability.
- No Nickel integration or profile registry in this slice.

## Decisions

### 1. Subcommand under existing radar command

**Choice:** Use `changebot tigerstyle-radar sample ...`.

**Rationale:** Keeps sample generation discoverable next to the command it configures and matches `radar-correlate sample` / `operator-stint sample` precedent.

**Implementation:** `run_tigerstyle_radar` dispatches to `run_tigerstyle_radar_sample` when the first argument is `sample`.

### 2. Explicit path inputs and conservative defaults

**Choice:** Require `--repository-root <path>`, accept optional `--fixture-path`, `--tool-version`, `--profile`, `--max-error-findings`, `--max-warning-findings`, `--fail-on-tool-failure`, and `--output`.

**Rationale:** `repository_root` is required by the actual config and making it explicit avoids ambient checkout inference. Conservative defaults match existing Rust defaults and documented operator policy.

### 3. Side-effect bounded validation only

**Choice:** Build the DTO and validate bounds/non-empty strings, but do not call scanner adapters or read referenced files.

**Rationale:** The sample command should be safe for cron/operator setup and copy/paste workflows.

## Risks / Trade-offs

- **Profile spelling remains serde-shaped** → The sample command supports friendly profile flag values but writes canonical serde values, avoiding docs drift.
- **No automatic fixture existence check** → Deliberate: reading/checking artifacts belongs to `tigerstyle-radar`, not config generation.
