## Phase 1: Spec foundation

- [x] Write proposal, design, delta specs, and implementation tasks for extraction radar report lane ✅ 0h 10m (started: 2026-05-05T01:09:32Z → completed: 2026-05-05T01:19:32Z)
- [x] Validate spec package with `openspec validate add-extraction-radar-report --strict --json` and `git diff --check` ✅ 0h 01m (started: 2026-05-05T01:21:27Z → completed: 2026-05-05T01:22:27Z)

## Phase 2: Core model and deterministic ranking

- [x] Add bounded `ExtractionCandidate`, `ExtractionRegion`, `ExtractionRadarReport`, exclusion reason, ranking, and classification models in `changebot-core` ✅ 0h 10m (started: 2026-05-05T01:12:27Z → completed: 2026-05-05T01:22:27Z)
- [x] Add core validation tests for bounds, stable sorting, generated/vendor/test-fixture exclusion, duplicate cluster ids, and malformed candidate data ✅ 0h 10m (started: 2026-05-05T01:12:27Z → completed: 2026-05-05T01:22:27Z)

## Phase 3: Scanner adapter and Vericoder-informed lowering

- [x] Inspect `../vericoder-mvp` radar/planning models and port only boundary-safe ideas for source spans, selected-text digests, backend provenance, no-mutation evidence, and artifact validation ✅ 0h 08m (started: 2026-05-05T01:22:36Z → completed: 2026-05-05T01:30:36Z)
- [x] Add a `changebot-std` scanner adapter for fixture-compatible normalized scanner JSON or `jscpd` JSON with structured backend-unavailable and malformed-output errors ✅ 0h 08m (started: 2026-05-05T01:22:36Z → completed: 2026-05-05T01:30:36Z)
- [x] Add multi-repo fixtures covering duplicated Rust helpers, generated/vendor exclusions, over-limit scanner output, and no source mutation ✅ 0h 08m (started: 2026-05-05T01:22:36Z → completed: 2026-05-05T01:30:36Z)

## Phase 4: CLI artifacts and optional reasoning

- [x] Add report-only `changebot extraction-radar --config <json> --state-dir <dir>` CLI path that writes fixed bounded artifacts without forge publication or source rewrites ✅ 0h 11m (started: 2026-05-05T01:30:52Z → completed: 2026-05-05T01:41:52Z)
- [x] Add optional neutral reasoning dry-run/execute wiring over top-ranked candidates using existing `Reasoning*` shell seams and typed response validation ✅ 0h 13m (started: 2026-05-05T01:41:45Z → completed: 2026-05-05T01:54:45Z)
- [x] Add `extraction-dashboard.json` summary fields for candidate count, high-confidence extraction count, repo spread, excluded cluster counts, and source artifact paths ✅ 0h 11m (started: 2026-05-05T01:30:52Z → completed: 2026-05-05T01:41:52Z)

## Phase 5: Documentation and verification

- [x] Document operator config, scanner expectations, artifact shapes, and Vericoder reference/reuse policy in README/operator docs ✅ 0h 06m (started: 2026-05-05T01:54:32Z → completed: 2026-05-05T02:00:32Z)
- [x] Run focused core/std/CLI tests, `cargo fmt --all`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `openspec validate add-extraction-radar-report --strict --json`, and `git diff --check` ✅ 0h 01m (started: 2026-05-05T02:00:32Z → completed: 2026-05-05T02:01:13Z)
- [x] Archive the completed OpenSpec after all implementation and verification tasks pass ✅ 0h 01m (started: 2026-05-05T02:01:13Z → completed: 2026-05-05T02:02:13Z)
