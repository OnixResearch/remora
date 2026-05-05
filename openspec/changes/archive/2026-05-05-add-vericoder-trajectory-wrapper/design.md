## Context

Changebot already imports and correlates `changebot.external-analysis.v1` artifacts, and real dogfood proved that a captured Vericoder trajectory record can be represented safely as source/evidence. The remaining manual step is assembling the normalized wrapper.

## Goals / Non-Goals

**Goals**
- Generate a validated Changebot external-analysis artifact from an explicit `vericoder.trajectory-record.v1` JSON file.
- Preserve provenance, source artifact/evidence references, proof/oracle status, original candidate span, and selected-text digest.
- Keep the command report-only and bounded.

**Non-Goals**
- Do not invoke Vericoder or depend on Vericoder runtime crates.
- Do not infer repositories from ambient checkouts.
- Do not mutate source, publish comments, create branches, or change gates.

## Decisions

### 1. CLI-only wrapper

**Choice:** Implement `changebot external-analysis wrap-vericoder` in the shell CLI.
**Rationale:** Wrapping is filesystem JSON I/O and belongs outside `changebot-core`; the core artifact schema already enforces deterministic validation.
**Alternative:** Add a generic registry now. Rejected because only the Vericoder trajectory shape has real dogfood evidence.

### 2. Explicit correlation inputs

**Choice:** Require `--repository-id` and allow optional `--selected-text-digest`, `--artifact-id`, `--invocation-id`, and `--trajectory-artifact-path` overrides.
**Rationale:** The raw Vericoder record has file/span/proof evidence but does not know Changebot repository ids or radar-selected text digests.

### 3. No digest computation dependency

**Choice:** Require `--trajectory-digest` so the source artifact reference is explicit and bounded.
**Rationale:** Avoids adding hashing dependencies while still preserving digest evidence; operators can compute it using their existing capture pipeline.

## Risks / Trade-offs

- **Manual digest remains:** The command removes wrapper JSON authoring but still requires a digest. Mitigated by making the digest a single explicit flag and documenting `sha256sum` usage.
- **Schema drift:** The helper validates the expected Vericoder record schema and required fields fail-closed.
