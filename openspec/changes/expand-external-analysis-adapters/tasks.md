## Phase 1: Spec Foundation

- [x] Define external-analysis adapter registry requirements, design choices, and implementation checklist.

## Phase 2: Registry and Contracts

- [ ] Add adapter descriptor/config schema with bounded capabilities and artifact kinds.
- [ ] Add positive and negative fixtures for at least two adapter kinds, including Vericoder as the existing pattern.

## Phase 3: CLI and Correlation

- [ ] Wire registry-driven wrapper/import commands without ambient tool execution.
- [ ] Extend dashboard summaries with per-adapter counts, advisory labels, and rejection diagnostics.

## Phase 4: Verification and Docs

- [ ] Document adapter authoring rules and authority boundaries.
- [ ] Verify with config lint, wrapper/import tests, radar correlation tests, strict OpenSpec validation, and dogfood gates.
