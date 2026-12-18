## Context

CodeRabbit's public surface includes automatic PR reviews, conversational `@coderabbitai` chat, review control commands, summaries/walkthroughs, one-click fixes, finishing touches, pre-merge checks, learnings, path instructions, broad analyzer/security integrations, issue workflows, and multiple product surfaces. Changebot already has deterministic review scheduling, neutral publication, dashboards, external-analysis ingestion, and dependency updates, but lacks several product-grade review loops.

## Goals / Non-Goals

**Goals:**
- Preserve `changebot-core` as deterministic data/model/validation logic.
- Add specs for missing CodeRabbit-class capabilities as bounded workflows.
- Keep provider-specific behavior inside shell adapters.
- Prefer report/dry-run-first implementation slices with explicit execute gates.

**Non-Goals:**
- Hosted SaaS implementation.
- Autonomous merge authority.
- Direct trust in reasoning output.
- GitHub-only model names in core APIs.

## Decisions

### 1. Command/comment conversations are event-sourced inputs

**Choice:** Model interactive review chat as bounded `ReviewInteractionEvent` observations plus planned `PostReviewReply`, `UpdateReviewState`, or `EscalateInteraction` effects.

**Rationale:** This preserves deterministic replay and avoids provider webhooks directly mutating core state.

**Alternative:** Let provider webhooks call reasoning and post replies directly. Rejected because it bypasses core validation and audit artifacts.

### 2. Autofix is a proposal workflow, not direct mutation

**Choice:** Finishing-touch operations produce bounded patch/test/docstring/conflict-resolution proposal artifacts first; applying them requires explicit guarded execution evidence.

**Rationale:** Matches existing Changebot apply/publish safety and prevents one-click UX from becoming unaudited mutation.

### 3. Learnings are scoped policy artifacts

**Choice:** Store learnings/instructions as repo/org-scoped bounded policy artifacts with provenance, confidence, expiration/review metadata, and path/AST selectors.

**Rationale:** CodeRabbit-like adaptation is useful, but stale or overbroad learned preferences can cause review drift.

### 4. Analyzer catalog remains adapter-first

**Choice:** Add tool descriptors, capabilities, and normalized observation contracts; keep raw tool execution and payload parsing in the shell.

**Rationale:** Broad analyzer support should not compromise FCIS or introduce raw stdout/source into core.

### 5. GitLab is the next provider adapter

**Choice:** Specify GitLab merge-request publication, review retrieval/publication, status/pipeline retrieval, and discovery behind the existing neutral `ForgeClient` shape.

**Rationale:** Existing specs mention GitLab, but current implementation does not expose GitLab provider wiring; this is the clearest forge-neutrality gap.

## Risks / Trade-offs

**Product surface creep** → Mitigate with separate bounded DTO/effect models and staged tasks.

**Learned preference drift** → Mitigate with provenance, scope, confidence, expiration, and deterministic lint/reporting.

**Provider mismatch** → Mitigate through explicit capability matrices and fail-closed diagnostics.

**Analyzer noise** → Mitigate through tool capability declarations, severity normalization, bounds, and report-only default authority.

## Validation Plan

- OpenSpec strict validation for this change.
- Existing spec validation after creation.
- Future implementation slices must add positive/negative tests for each new DTO, provider capability mismatch, malformed reasoning response, and over-bound artifact path.
