## Context

`operator-stint sample` already reduced hand-authored DTO mistakes. Radar correlation has the same ergonomics problem but simpler scope: generate the config file, not the input artifacts.

## Decisions

### Generate config only

**Choice:** `radar-correlate sample` emits `RadarCorrelateConfigFile` with explicit artifact paths supplied by flags.

**Rationale:** The command stays side-effect-light and does not need to inspect or synthesize scanner output.

**Rejected:** Generating fake extraction/Tiger/external artifacts; that would blur the line between config ergonomics and test fixtures.

### Conservative defaults

The sample includes `null` policy/bounds fields where existing runtime defaults apply, and fixed `max_artifact_bytes` / `max_dashboard_candidate_ids` values matching current examples.

## Validation Plan

- Unit test stdout sample deserializes to `RadarCorrelateConfigFile`.
- Unit test `--output` writes JSON that `radar-correlate --config` can consume with fixture artifacts.
- Live CLI smoke runs sample→radar-correlate over temp artifacts.
