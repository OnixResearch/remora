## Context

The runner validates the Nickel-exported manifest, lints each stage immediately before execution, executes supported local stages, and records per-stage report paths. Expected report artifact paths are deterministic from manifest `state_dir` and stage kind.

## Goals / Non-Goals

**Goals:**
- Let operators explicitly resume a manifest run without re-executing stages whose expected report artifact already exists.
- Preserve lint-before-stage validation for skipped and executed stages.
- Make skip decisions visible in structured receipts.

**Non-Goals:**
- No content-hash/provenance attestation of pre-existing report artifacts in this slice.
- No Nickel execution, external tool registry, forge mutation, or reasoning execute authority.
- No automatic resume without an explicit CLI flag.

## Decisions

### 1. Explicit `--resume` flag

**Choice:** `pipeline run` accepts `--resume`. Without it, existing behavior remains: stages execute in manifest order.

**Rationale:** Resume changes side-effect behavior and should be operator-visible, not ambient.

### 2. Report-path based completion

**Choice:** A stage is completed for resume purposes only when its deterministic expected report path exists as a file. The runner still lints that stage before deciding to skip it.

**Rationale:** Existing stages already write bounded reports at deterministic paths. Checking only the expected report path avoids scanning ambient state directories.

### 3. Structured skip receipts

**Choice:** Skipped stages use `status: "skipped"` and include the existing report path in the stage receipt. The aggregate report adds `skipped_stage_count`.

**Rationale:** Operators and CI should distinguish fresh execution from resume decisions without parsing prose.

## Risks / Trade-offs

**Stale report artifact** → This slice only skips on file existence after lint. Future work can add report schema/digest validation if operators need stronger artifact reuse guarantees.

**Downstream lint dependencies** → Lint-before-stage still runs before skip, so downstream config/artifact path drift remains fail-closed.
