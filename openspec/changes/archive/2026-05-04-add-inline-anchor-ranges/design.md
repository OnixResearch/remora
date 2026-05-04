## Context

`ReviewInlineAnchor` currently stores commit, path, terminal line, and side. GitHub supports multi-line review comments through `start_line` and `start_side`; Forgejo/Gitea review endpoint support is currently modeled only for single old/new positions.

## Decisions

### 1. Optional neutral range-start metadata

**Choice:** Add optional `start_line` and `start_side` fields to `ReviewInlineAnchor`, where absent means single-line compatibility.

**Rationale:** This preserves existing JSON while allowing core and shell contracts to carry explicit range intent.

### 2. GitHub maps ranged anchors, Forgejo/Gitea falls back

**Choice:** GitHub includes `start_line` and `start_side` when present. Forgejo/Gitea treats ranged anchors as unsupported by its verified contract and uses issue-thread fallback.

**Rationale:** GitHub's endpoint contract is explicit; Forgejo/Gitea's modeled request only has single old/new positions.

## Risks / Trade-offs

- Ranged inline anchors can be malformed. Mitigation: validation requires one-based lines and start/end ordering.
- Provider behavior can drift. Mitigation: adapter tests assert exact request bodies and fallback channel selection.
