## Context

Changebot already ingests normalized external-analysis artifacts and has a Vericoder trajectory wrapper. The next step is a reusable contract for additional wrappers.

## Goals / Non-Goals

**Goals:** normalize explicit artifacts, preserve provenance/no-mutation evidence, provide stable diagnostics, and support dashboard correlation.

**Non-Goals:** spawning arbitrary tools by default, trusting external findings as gates, or linking tool-specific crates into core.

## Decisions

### 1. Registry describes wrappers, not core dependencies

**Choice:** Adapter entries live in shell/config and produce normalized artifacts consumed by existing validators.

**Rationale:** Keeps core deterministic and avoids dependency sprawl.

### 2. Provenance is required

**Choice:** Every accepted artifact carries bounded tool kind/version/invocation/capability/source evidence.

**Rationale:** Operators need to judge advisory evidence quality.

### 3. Advisory authority by default

**Choice:** External evidence can rank or summarize but not fail deterministic gates unless a later policy explicitly opts in.

**Rationale:** Prevents untrusted tools from silently controlling automation.

## Risks / Trade-offs

**Adapter sprawl** → require a small registry schema, shared validators, and fixture-based contracts before adding each tool.

**False confidence** → dashboards must label external evidence source and advisory status.
