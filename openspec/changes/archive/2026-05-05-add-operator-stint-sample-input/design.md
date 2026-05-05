## Context

`operator-stint` currently validates and persists an explicit `OperatorStint` JSON file. The dogfood run proved the status bootstrap, but also showed that creating valid input requires knowing exact DTO fields and serde enum encoding.

## Goals / Non-Goals

**Goals:**
- Emit valid JSON accepted by the existing `operator-stint --input` path.
- Support deterministic overrides for common operator-visible fields.
- Avoid credentials, token discovery, network calls, or provider inference.

**Non-Goals:**
- Executing a full autonomous stint.
- Reading Hermes chat transcripts.
- Inferring forge credentials or remotes from ambient environment state.

## Decisions

### 1. Subcommand under operator-stint

**Choice:** Add `operator-stint sample` rather than a separate root command.
**Rationale:** The sample exists solely to produce input for the existing operator-stint artifact writer.
**Alternative:** A docs-only template was rejected because it would still drift from Rust DTO serialization.

### 2. Bounded synthetic receipts

**Choice:** The sample includes a successful verification receipt and pushed commit metadata as explicit placeholders/overrides.
**Rationale:** The generated file should immediately exercise the healthy status path while remaining obviously editable.
**Implementation:** Build the DTO in Rust, validate with `OperatorBounds::conservative_default`, then serialize with the same `to_json` helper used elsewhere.

## Risks / Trade-offs

**Placeholder realism** → Mitigated by exposing override flags and using deterministic plain-git defaults with no secrets.
**Schema drift** → Mitigated by constructing core DTOs rather than maintaining a static JSON blob.
