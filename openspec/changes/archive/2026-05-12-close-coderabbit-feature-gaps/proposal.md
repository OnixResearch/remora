## Why

Changebot is already strong as a deterministic, forge-neutral CLI/schedule/artifact system, but the current product surface is still behind CodeRabbit in interactive pull-request review, first-class UX, learnings, broad analyzer integration, pre-merge reviewer lifecycle, issue workflow, and GitLab coverage. Capturing these gaps as OpenSpecs lets us drain them incrementally without weakening Changebot's FCIS/Tiger Style boundaries.

## What Changes

- **Interactive review assistant**: add a forge-neutral command/comment event model for PR/MR conversations, review-control commands, and bounded replies.
- **Autofix and finishing touches**: add explicit one-click/applyable fix, unit-test, docstring, simplify-code, and conflict-resolution proposal workflows with guarded mutation.
- **Review walkthrough and pre-merge lifecycle**: add rich human-facing walkthrough artifacts and request-changes/approval status automation based on deterministic checks.
- **Knowledge and instruction model**: add repo/org learnings, guideline ingestion, path/AST-scoped instructions, and bounded context selection.
- **Analyzer catalog**: expand external analyzer registry toward a configured multi-tool review/security surface rather than one-off imports.
- **Issue workflow**: add issue creation, enrichment, and planning as report-first workflows.
- **GitLab adapter**: close the clearest forge-neutrality gap with native GitLab merge-request publication/review/status/discovery support.
- **Product surfaces**: specify CLI/IDE/chat/webhook/service surfaces without moving core logic out of deterministic models.

## Capabilities

### New Capabilities
- `interactive-review-assistant`: command/comment driven review chat and control.
- `review-finishing-touches`: guarded generated patch/test/docstring/conflict-resolution proposals.
- `review-knowledge-base`: bounded repo/org learnings and scoped instructions.
- `issue-workflow`: issue creation, enrichment, and issue-to-plan artifacts.
- `product-surfaces`: IDE/chat/webhook/service entrypoints around existing CLI/service core.

### Modified Capabilities
- `code-review`: richer walkthroughs, pre-merge lifecycle, analyzer-backed findings, and interactive replies.
- `forge-integration`: GitLab provider adapter and reviewer-state mapping.
- `hermes-orchestration`: validated reasoning for conversational and product-surface workflows.

## Impact

- **Files**: OpenSpec deltas under `openspec/changes/close-coderabbit-feature-gaps/`.
- **APIs**: future core DTOs/effects for commands, learnings, finishing-touch proposals, issue artifacts, and GitLab capabilities.
- **Dependencies**: no new dependency required by this spec package.
- **Testing**: validate with `openspec validate close-coderabbit-feature-gaps --strict --json`, `openspec validate --specs --json`, and `git diff --check`.

## Non-Goals

- Building a SaaS dashboard in this change.
- Granting LLM output direct mutation, publication, approval, or gate authority.
- Making GitHub terminology primary in the core model.
- Storing secrets, raw provider payloads, raw source trees, or unbounded conversation history in knowledge artifacts.
