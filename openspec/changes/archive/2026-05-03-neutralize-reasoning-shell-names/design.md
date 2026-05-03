## Context

The core effect schema is still named `AskHermes` and uses `HermesRequest`/`HermesResponse` as stable typed JSON contracts. The shell execution seam, however, now dispatches to Hermes or Clankers through `ReasoningCommandTemplate`.

## Goals / Non-Goals

**Goals:**
- Make std-shell execution types read as generic reasoning infrastructure.
- Avoid changing serialized operator config, artifact filenames, or core typed schema names.
- Preserve bounded command validation and the data-driven command template seam.

**Non-Goals:**
- Rename core `HermesRequest`/`HermesResponse` JSON contracts.
- Rename the existing `changebot hermes` compatibility command or existing artifact filenames.
- Add new providers or change command-line semantics.

## Decisions

### 1. Neutral std-shell names

**Choice:** Rename shell client/config/runner/output types to `Reasoning*`.
**Rationale:** These are the interface seams operators and future shell adapters see; neutral names prevent implicit Hermes-only coupling.
**Alternative:** Keep names and rely on docs. Rejected because it preserves misleading type names.

### 2. Compatibility boundary

**Choice:** Leave core schema names, CLI flags, and serialized artifact field names unchanged.
**Rationale:** The core schema is an existing compatibility contract and the user explicitly wants Hermes and Clankers support without churn.
**Alternative:** Rename every `Hermes*` symbol everywhere. Rejected as too broad and potentially breaking.

## Risks / Trade-offs

**Incomplete rename** → Use compiler errors and targeted searches for shell-only `HermesCli`/`HermesCommand`/`HermesClient` leftovers.

**Compatibility churn** → Keep JSON field names and command flags stable; only Rust implementation seams and docs are neutralized.
