## Phase 1: OpenSpec foundation

- [x] Create proposal/design/tasks for a neutral external analysis tool adapter change.
- [x] Add architecture and orchestration delta requirements for bounded external tool artifacts and Vericoder-style evidence ingestion.
- [x] Validate the active OpenSpec change with `openspec validate add-external-analysis-tool-adapters --strict` and commit the spec package.

## Phase 2: Core model slice

- [x] Add bounded `changebot-core` DTOs for external analysis artifact envelopes, tool provenance, normalized observations, evidence refs, diagnostics, and no-mutation evidence.
- [x] Add core validators and invalid-path tests for unknown schema versions, unsupported tool kinds, oversized observations, missing provenance, missing no-mutation evidence, unbounded snippets, and unsupported mutation claims.

## Phase 3: Shell/CLI adapter slice

- [x] Add fixture/file ingestion for normalized `changebot.external-analysis.v1` artifacts under explicit input and state paths.
- [x] Add a Vericoder-style artifact adapter that lowers proof/trajectory/span evidence into bounded normalized observations without depending on Vericoder runtime crates.
- [x] Emit deterministic adapter reports listing accepted, rejected, truncated, unsupported, and diagnostic counts with source artifact references.

## Phase 4: Correlation and operator visibility

- [x] Allow extraction-radar / Tiger Style / external-analysis artifacts to be correlated by normalized span, selected-text digest, repository ref, and source artifact id.
- [x] Update operator docs with safe examples for importing Vericoder MVP artifacts and other tool outputs.
- [x] Add live smoke fixtures proving valid imported artifacts can produce report-only dashboards and invalid artifacts fail closed.

## Phase 5: Verification and archive

- [x] Run focused tests, workspace checks, OpenSpec validation, `git diff --check`, and `nix flake check -L`.
- [ ] Archive the OpenSpec change after implementation tasks are complete and verify canonical specs preserve existing scenarios.
