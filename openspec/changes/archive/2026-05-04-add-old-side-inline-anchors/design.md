## Context

`ReviewInlineAnchor` already has neutral side metadata and provider request builders already map `Left` for GitHub and Forgejo/Gitea single-line inline comments. Diff parsers currently do not emit anchors for deletion-only lines.

## Goals / Non-Goals

**Goals:**
- Parse left hunk starts explicitly.
- Emit bounded `ReviewInlineSide::Left` anchors for deletion lines.
- Keep right-side addition/context anchors unchanged.
- Keep fallback for provider/range cases without explicit support.

**Non-Goals:**
- No multi-line old-side range publishing expansion.
- No provider support beyond GitHub and Forgejo/Gitea in this slice.

## Decisions

### 1. Track both hunk sides

**Choice:** parse left and right hunk starts and advance each side according to unified diff line type.
**Rationale:** deletion lines consume only the old side, additions consume only the new side, and context consumes both.

### 2. Reuse neutral side metadata

**Choice:** push inline anchors with explicit `ReviewInlineSide::Left` for deletion lines.
**Rationale:** the core model already carries side and providers already have mapping functions.

## Risks / Trade-offs

**Provider semantics drift** → contract tests assert exact request side/position fields.
**Anchor explosion** → existing per-file anchor cap remains enforced.
