## Context

The current repo already uses Nickel for typed operator policy under `config/changebot/`, while Rust owns deterministic core validation. Recent radar pipeline work added generated samples, semantic config linting, and structured config-lint diagnostics. The remaining usability gap is that multi-stage pipeline configs are still separate JSON files whose paths and artifact roles must line up manually.

## Goals / Non-Goals

**Goals:**

- Make Nickel the human-authored source for reusable radar/external-analysis pipeline config presets.
- Require both Nickel static typing (`:` annotations for exported module functions/records where useful) and runtime contracts (`|` field contracts/custom validators) for human-edited pipeline inputs.
- Derive all stage config JSON from one bounded root/state/artifact model.
- Preserve Rust validation as the final authority and keep `changebot-core` Nickel-free.

**Non-Goals:**

- Do not make Nickel validate persisted runtime artifacts or external tool output schemas.
- Do not add secrets to Nickel files; only environment variable names or non-secret paths/policy are allowed.
- Do not execute scanners, reasoning CLIs, forge calls, or repository mutations from Nickel export.
- Do not remove existing Rust sample/demo commands.

## Source-of-Truth Decision

**Choice:** Use a `nickel-authored` source-of-truth model for human-authored pipeline configuration, while retaining `rust-derived`/Rust-owned validation for serialized artifacts and core DTO invariants.

**Rationale:** Pipeline config combines paths, defaults, enum choices, and operator policy that benefit from Nickel merges/defaults/contracts. Artifact envelopes, imported external-analysis observations, config lint diagnostics, and core domain decisions are untrusted or persisted Rust data and must continue to be validated fail-closed in Rust.

**Rejected alternative:** Generate Nickel contracts from every Rust artifact/config DTO and ask Nickel to validate the whole pipeline. This would create two validation surfaces for untrusted artifacts, add freshness burdens before the operator benefit is proven, and risks blurring the FCIS boundary.

## Technical Approach

1. Add a pipeline Nickel schema/module, for example `config/changebot/pipeline-schema.ncl`, with:
   - closed record contracts for pipeline roots, state/output directories, repository ids, relative paths, external-source kind, and Tiger Style policy;
   - custom contracts for non-empty strings, positive/non-negative integers, workspace-relative paths, sha256 digests where needed, and known enum values;
   - static type annotations on exported generator functions/records where Nickel can catch authoring mistakes before contract evaluation.
2. Add one or more preset modules, for example `config/changebot/pipeline-default.ncl`, that derive:
   - `extraction-radar-config.json`;
   - `tigerstyle-radar-config.json`;
   - `external-analysis-config.json` or wrapper input config metadata as appropriate;
   - `radar-correlation-config.json`;
   - optional manifest/report listing generated paths and lint order.
3. Keep exported JSON compatible with existing Rust CLI config shapes so `changebot config lint --kind ... --input ... --output ...` remains the final validation gate.
4. Document and test the chain:
   - `nickel typecheck <pipeline>.ncl`;
   - `nickel export <pipeline>.ncl --field <stage-or-manifest>` or equivalent exports;
   - `changebot config lint` for each generated config in dependency order;
   - optional `pipeline lint` integration if that command lands in the same or a follow-up slice.

## Validation Plan

- Positive Nickel fixture typechecks and exports all stage configs.
- Negative Nickel fixtures fail before export for stale Tiger Style keys, unknown external-source kind, absolute paths, empty repository ids, invalid digest forms, and invalid numeric bounds.
- Exported configs pass existing Rust `config lint` semantic validation once referenced fixture artifacts exist.
- Miswired generated paths are caught either by Nickel contracts/derivation invariants or by Rust structured diagnostics without parsing human prose.
- `changebot-core` remains free of Nickel imports/dependencies.

## Risks / Trade-offs

**Two validation layers can drift** → Keep Nickel scoped to human-authored config, run exported JSON through Rust lint in tests, and document Rust as final authority.

**Nickel export ergonomics may be clumsy for multiple files** → Start with explicit documented `nickel export --field ...` commands or a thin shell/std helper only if tests show repeated boilerplate.

**Over-modeling before more real pipelines exist** → Implement the smallest radar/external-analysis generator first and leave tool registries or SARIF/JUnit outputs for future OpenSpecs.
