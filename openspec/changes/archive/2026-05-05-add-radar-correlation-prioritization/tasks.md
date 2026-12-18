## Phase 1: OpenSpec foundation

- [x] Write proposal, design, delta specs, and implementation tasks for radar correlation prioritization. ✅ 0h 12m (started: 2026-05-05T08:27:00Z → completed: 2026-05-05T08:39:00Z)

## Phase 2: Core correlation model

- [x] Add bounded correlation input, overlap evidence, score-component, prioritized report, dashboard, and validation models in `changebot-core`. ✅ 0h 20m (started: 2026-05-05T12:27:22Z → completed: 2026-05-05T12:47:22Z)
- [x] Add deterministic span-overlap/ranking helpers with stable tie-breaking, severity/group weighting, quality score caps, and structured unmatched-artifact diagnostics. ✅ 0h 20m (started: 2026-05-05T12:27:22Z → completed: 2026-05-05T12:47:22Z)
- [x] Add invalid-path and bound-exhaustion tests for duplicate candidate IDs, oversized paths/messages, too many overlaps, schema mismatch markers, and empty/no-overlap runs. ✅ 0h 20m (started: 2026-05-05T12:27:22Z → completed: 2026-05-05T12:47:22Z)

## Phase 3: Shell artifact adapter and fixtures

- [x] Add `changebot-std` artifact adapters that consume existing extraction and Tiger Style radar artifacts, validate schema versions/bounds, and lower them into core correlation inputs. ✅ 0h 09m (started: 2026-05-05T12:47:20Z → completed: 2026-05-05T12:56:20Z)
- [x] Add fixtures for valid correlated findings, no-overlap findings, missing/stale artifacts, malformed JSON, unsupported schema versions, oversized artifacts, and path/repository mismatches. ✅ 0h 09m (started: 2026-05-05T12:47:20Z → completed: 2026-05-05T12:56:20Z)
- [x] Prove the adapter does not re-run scanners, inspect raw source files, preserve credentials, or mutate scanned repositories. ✅ 0h 09m (started: 2026-05-05T12:47:20Z → completed: 2026-05-05T12:56:20Z)

## Phase 4: CLI and fixed artifacts

- [x] Add a scheduler-friendly `changebot radar-correlate --config <json> --state-dir <dir>` entrypoint with explicit source artifact paths, bounds, policy weights, and dry-run fixture support. ✅ 0h 11m (started: 2026-05-05T12:57:03Z → completed: 2026-05-05T13:08:03Z)
- [x] Write bounded `radar-correlation-input.json`, `radar-correlation-overlaps.json`, `radar-correlation-report.json`, and `radar-correlation-dashboard.json` artifacts under the explicit state directory. ✅ 0h 11m (started: 2026-05-05T12:57:03Z → completed: 2026-05-05T13:08:03Z)
- [x] Add live CLI smoke and no-mutation tests showing only state-dir artifacts are written and source radar artifacts are read-only inputs. ✅ 0h 11m (started: 2026-05-05T12:57:03Z → completed: 2026-05-05T13:08:03Z)

## Phase 5: Optional reasoning seam

- [x] Add bounded reasoning request/response models for classifying top correlated extraction candidates, with typed validation and dry-run artifact support. ✅ 0h 12m (started: 2026-05-05T13:08:28Z → completed: 2026-05-05T13:20:28Z)
- [x] Add tests for valid advisory classifications, malformed responses, oversized response fields, disabled reasoning, and provider failure preserving deterministic reports. ✅ 0h 12m (started: 2026-05-05T13:08:28Z → completed: 2026-05-05T13:20:28Z)

## Phase 6: Operator docs and verification

- [x] Document how operators run extraction radar, Tiger Style radar, and radar correlation as separate cron-safe stages; include artifact paths, policy weights, and dashboard interpretation. ✅ 0h 08m (started: 2026-05-05T13:20:13Z → completed: 2026-05-05T13:28:13Z)
- [x] Run focused package tests, workspace check, clippy, strict OpenSpec validation, and `git diff --check`. ✅ 0h 01m (started: 2026-05-05T13:28:13Z → completed: 2026-05-05T13:29:38Z)
- [x] Archive this change after implementation and verification, preserving canonical spec content and artifact evidence. ✅ 0h 00m (started: 2026-05-05T13:29:38Z → completed: 2026-05-05T13:29:38Z)
