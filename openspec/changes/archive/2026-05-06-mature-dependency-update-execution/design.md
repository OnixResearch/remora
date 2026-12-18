## Context

The project has bounded manifest discovery and extensive review/orchestration evidence patterns. The missing update path is a safe shell implementation that can mutate only an isolated worktree and report what happened.

## Goals / Non-Goals

**Goals:** bounded discovery, single-update execution slices, commit/check evidence, rollback/block receipts, and forge-optional drafts.

**Non-Goals:** bulk unbounded updates, ambient package-manager behavior, provider publication, or core filesystem/process execution.

## Decisions

### 1. Single-candidate first

**Choice:** Implement one selected update candidate per run before batch updates.

**Rationale:** Easier evidence, safer rollback, and smaller operator review surface.

**Alternative:** Batch all updates immediately. Rejected because failure attribution and rollback become harder.

### 2. Shell owns package manager and git effects

**Choice:** Core returns bounded plans/effects; `changebot-std` executes package manager, git, and checks.

**Rationale:** Preserves FCIS boundaries and no_std core determinism.

### 3. Forge is not required

**Choice:** The output is a neutral draft artifact plus local branch/commit evidence even without a forge adapter.

**Rationale:** Supports bare Git/internal repositories and enables later publication adapters.

## Risks / Trade-offs

**Package-manager diversity** → start with Cargo-compatible fixtures and adapter contracts, then add ecosystems behind the same bounded shell seam.

**Unintended repo mutation** → use isolated worktrees, explicit branch names, clean-state checks, rollback evidence, and opt-in push.
