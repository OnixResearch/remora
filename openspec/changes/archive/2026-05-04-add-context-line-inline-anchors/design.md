## Context

Provider diff parsers already track the right-hand line number for additions and populate neutral `ReviewInlineAnchor` values. Unified diff context lines start with a single space and represent unchanged lines visible on both sides. For inline publication, using the right side is the safest provider-neutral choice already supported by GitHub and Forgejo/Gitea single-line inline requests.

## Decisions

### 1. Context lines produce right-side anchors

**Choice:** When a diff line starts with a single space and a right-hand line number is active, providers SHALL record a `ReviewInlineAnchor` with `side = Right` and the current right-hand line.

**Rationale:** This exposes explicit provider-observed context targets without inventing old-side positions or deletion semantics.

**Alternative:** Model both left and right anchors for context. Rejected for this slice because publication endpoints differ and duplicate anchors can make deterministic matching ambiguous.

### 2. Deletion-only lines remain unsupported

**Choice:** Deletions increment deleted-line counts but do not emit inline anchors.

**Rationale:** Old-side comments need provider-specific semantics that should be modeled and tested separately.

## Validation

- Update GitHub and Forgejo/Gitea parser contract tests to assert context anchors and addition anchors.
- Keep inline anchor cap tests failing closed.
- Run full cargo/OpenSpec/Nix verification before commit.
