## Context

`config/changebot/pipeline-schema.ncl` exports a pipeline manifest with Nickel-only authority, and `scripts/check-nickel-pipeline-configs.sh` verifies the exported manifest. The runtime DTO currently ignores unknown manifest fields unless modeled explicitly, so the CLI can be made stricter without changing core behavior.

## Goals / Non-Goals

**Goals:**
- Model contract-authority metadata in the CLI manifest DTO.
- Validate owner, mode, and forbidden parallel export policy before pipeline execution or aggregate linting.
- Emit bounded field-specific diagnostics that tests can assert.

**Non-Goals:**
- Moving Nickel evaluation into Rust.
- Adding JSON Schema exports.
- Changing stage semantics or artifact formats beyond authority validation.

## Decisions

### 1. Validate at the shell manifest boundary

**Choice:** Add an optional or required `contract_authority` DTO near `PipelineLintManifest` and call validation from existing manifest validation.

**Rationale:** The manifest is shell-side input. This keeps fail-closed behavior close to existing schema/lint-order checks and avoids core coupling.

**Alternative:** Rely only on shell scripts. Rejected because CLI users can run pipeline commands directly.

### 2. Keep Nickel as source, Rust as checker

**Choice:** Rust checks the exported values but does not generate or own the policy wording.

**Rationale:** This respects the Nickel-only external contract policy while preserving Rust runtime validation for untrusted JSON.

## Risks / Trade-offs

**Fixture breakage** → Update checked-in or generated fixture manifests and tests together.

**Over-strict legacy manifests** → If legacy manual manifests must remain supported, gate strict authority on `schema_version = "changebot.nickel-pipeline.v1"` and document the requirement.
