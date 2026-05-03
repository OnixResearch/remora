## Context

`changebot-core` already plans `CodeReviewInput` into neutral review effects. `changebot-std` already has neutral `ForgeClient` methods and an in-memory contract client suitable for no-provider dry-run evidence. Hermes CLI execution is already bounded and validated.

## Decisions

### Review CLI stays artifact/JSON oriented

Choice: add `changebot review --input <json>` with explicit modes.

Rationale: this mirrors scan/plan/apply/hermes/orchestrate and avoids a daemon or provider-specific adapter in this slice.

### Dry-run publication uses neutral contract only

Choice: `--publish-dry-run` validates and records neutral review effects through the in-memory forge contract.

Rationale: operators can see what comments/summaries/patch artifacts would be produced without resolving tokens or calling forge APIs. Real Forgejo/GitHub/GitLab review endpoints remain separate future adapters.

### Hermes execution remains explicit

Choice: `--hermes-dry-run` validates extracted `AskHermes` requests; `--hermes-execute` runs the bounded Hermes CLI client and persists validated responses in the command report.

Rationale: preserves FCIS boundaries and existing Hermes shell policy.

## Risks

- Risk: operators may assume dry-run publication posted comments. Mitigation: reports use `publish_mode: dry-run` and docs state no provider calls.
- Risk: Hermes findings are not yet folded into a second review publication plan. Mitigation: report validated Hermes responses for a follow-up reconciliation slice.
