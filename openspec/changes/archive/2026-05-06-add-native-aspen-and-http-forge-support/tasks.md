## Phase 1: Spec Foundation

- [x] [serial] Define native dual-provider scope for HTTP API forges and Aspen forge.
- [x] [serial] Record design choices for transport/provider separation and Aspen object-id mapping evidence.

## Phase 2: Core Model

- [x] [serial] Add neutral provider-family and transport-kind DTOs without provider-specific planning logic.
- [x] [serial] Add bounded object-id mapping evidence for Git SHA-1 to provider-native object ids.
- [x] [parallel] Add core validation tests for HTTP-native, Aspen-native, and Git-only capability matrices.

## Phase 3: Aspen Provider Shell

- [x] [serial] Add an Aspen provider adapter behind `ForgeClient` for draft Patch COB creation from prepared ChangeRequest evidence.
- [x] [serial] Require explicit base/head SHA-1 to BLAKE3 mapping evidence before Aspen Patch creation.
- [x] [parallel] Add token-free Aspen fixture tests using a fake/bounded Aspen publication seam.
- [x] [parallel] Add operator-facing Aspen provider result handles and redacted/bounded diagnostics.

## Phase 4: HTTP Provider Parity

- [x] [parallel] Add regression coverage proving GitHub/Forgejo/Gitea publication and review paths do not require Aspen mapping fields.
- [x] [parallel] Add config lint examples for HTTP-native, Aspen-native, and Git-only repositories.
- [x] [parallel] Update operator docs to explain native provider families and transport/provider separation.

## Phase 5: Verification and Archive

- [x] [serial] Run focused Rust tests, provider smoke/config-lint checks, strict OpenSpec validation, and `git diff --check`.
- [x] [serial] Archive the change after all implementation tasks are complete and validate touched canonical specs.
