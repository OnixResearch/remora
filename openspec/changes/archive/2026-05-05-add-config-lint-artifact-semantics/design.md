## Context

`config lint` currently validates config shape, bounds, and stale Tiger Style policy keys, but it does not inspect the explicit artifact paths named by configs. Runtime commands later fail when a config path points at the wrong artifact handoff.

## Decisions

### 1. Read explicit paths only

**Choice:** Semantic lint reads only paths named inside the selected config. It does not infer sibling state directories or run prior pipeline stages.

**Rationale:** This catches the highest-value wiring errors while preserving cron-safe, no-mutation behavior.

### 2. Validate artifact kind by schema/command envelope

**Choice:** Lint checks small JSON envelopes for expected schema/version and command fields where available:

- extraction radar scanner input: accepted by the existing scanner parser.
- external-analysis import config: each path must be a validated `changebot.external-analysis.v1` artifact.
- radar correlation config: extraction candidates must be `changebot.extraction-candidates.v1`; Tiger Style paths must be `changebot.tigerstyle-findings.v1`; external-analysis paths must be either a validated normalized external-analysis artifact or an `external-analysis` import report whose listed artifacts are validated.
- Tiger Style radar fixture paths, when present, must exist as files, but NDJSON is not parsed during config lint beyond path/readability bounds.

**Rationale:** Schema/command checks are cheap, deterministic, and catch artifact-kind mismatches without executing a stage.

### 3. Fail closed through existing typed errors

**Choice:** Mismatches return `InvalidPolicy`/bounded errors with field names tied to the config surface.

**Rationale:** Existing callers already treat config lint failures as hard preflight failures.

## Risks / Trade-offs

- Semantic lint can fail before upstream artifacts exist. Operators should run it after generating or capturing explicit artifacts, or use sample/config-shape lint only before artifact production in a future mode.
- Scanner and Tiger Style fixture formats remain heterogeneous; extraction scanner validation reuses the existing parser, while Tiger Style fixture lint stays at path/readability scope to avoid duplicating runtime NDJSON handling.
