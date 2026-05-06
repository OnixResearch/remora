## Context

`AspenForgeClient` already maps a neutral `ChangeRequestDraft` to an Aspen Patch request when explicit same-repository object-id mapping evidence is present. The missing seam is a scheduler/operator-facing command that exercises this path with persisted artifacts.

## Goals

- Keep the command token-free and dry-run-only.
- Require explicit repository, draft, adapter config, and mapping evidence input.
- Write bounded `aspen-patch-request.json` and `aspen-patch-result.json` artifacts.
- Fail closed before artifact success when mapping evidence is malformed or for a non-Aspen repository.

## Non-Goals

- No live Aspen daemon mutation.
- No inferred Git SHA-1 -> Aspen BLAKE3 mapping.
- No Review COB publication yet.

## Decisions

### 1. Recording publisher as the first operator seam

**Choice:** the command uses `RecordingAspenPatchPublisher`.
**Rationale:** this proves the Changebot mapping/request contract without credentials, daemon availability, or network state.
**Alternative:** invoke Aspen directly now; rejected until the public local Patch COB API/CLI contract is pinned.

### 2. Single JSON input

**Choice:** input contains `repository`, `draft`, and `config`.
**Rationale:** this is easy to generate from future operator pipelines and easy to lint/smoke in Nix.

## Validation Plan

- CLI unit tests for success and malformed mapping rejection.
- Live `cargo run -- aspen-patch-dry-run ...` smoke over the checked-in fixture.
- Nix check exercising the script harness.
- Strict OpenSpec validation and whitespace checks.
