## Context

Existing neutral types distinguish repositories and change requests, but many flows still assume publication is the end state. A Git-only adapter lets Changebot prepare evidence for manual review or external systems.

## Goals / Non-Goals

**Goals:** support local paths and bare remotes, produce bounded artifacts, optionally push branches with verification, and fail closed for missing forge features.

**Non-Goals:** inventing change request semantics for bare Git, scraping web UIs, or ambient remote mutation.

## Decisions

### 1. Git capability is distinct from forge capability

**Choice:** Model clone/fetch/branch/commit/push/diff/check as Git capabilities and publication/review comments as forge capabilities.

**Rationale:** Prevents accidental provider calls and makes operator status accurate.

**Alternative:** Treat Git-only as a fake forge. Rejected because it blurs safety and UX boundaries.

### 2. Artifacts remain publication-ready but not published

**Choice:** Git-only runs write neutral draft and diff artifacts that a human or later adapter can consume.

**Rationale:** Preserves Changebot’s core value without requiring provider APIs.

### 3. Push is opt-in and verified

**Choice:** Branch push requires explicit config and post-push ref verification.

**Rationale:** Bare Git remotes can still be sensitive mutation targets.

## Risks / Trade-offs

**Operator confusion** → final status must clearly say `publication_blocked: missing_forge_capability` while listing manual artifacts.

**Remote mutation safety** → require explicit remote/ref namespace and verify pushed object IDs.
