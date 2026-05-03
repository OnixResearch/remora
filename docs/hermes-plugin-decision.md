# Hermes Plugin Decision

Status: deferred — no plugin is justified for the current implementation milestone.

## Decision

Changebot remains CLI/service-first. The existing CLI, repo-local operator policy, Nickel runtime policy export, and Hermes cron workflow are sufficient for scan, plan, dry-run apply, guarded isolated execution, and reporting.

A Hermes plugin MUST NOT become a required runtime dependency until operators document a concrete workflow gap that cannot be served safely through CLI JSON and cron orchestration.

## Current coverage without a plugin

| Workflow | Current path | Plugin needed? |
| --- | --- | --- |
| Manifest discovery | `changebot scan --root <repo> --max-depth <n> --max-manifests <n>` | No |
| Update planning | `changebot plan --input <plan-input.json> --config <policy.json>` | No |
| Dry-run apply/reporting | `changebot apply --plan <plan.json> --dry-run` and `changebot report --plan <plan.json>` | No |
| Guarded isolated execution | `changebot apply --plan <plan.json> --execute --isolated-worktree <path>` | No |
| Operator policy | `docs/operator-policy.md` plus `config/changebot/*.ncl` export and Rust validation | No |
| Hermes orchestration | Hermes cron prompt loads the repo policy and treats CLI JSON as source of truth | No |

## Plugin justification criteria

A future Hermes plugin is justified only when a proposal identifies at least one concrete first-class UX or integration gap, such as:

- Native Hermes UI/dashboard panels for queued updates, risk summaries, or escalations.
- Native Hermes tool commands that need richer structured interactivity than CLI JSON.
- Webhook registration or long-lived event ingestion that is impractical through cron.
- Credential/session brokering that is safer as a Hermes-managed tool than as CLI environment state.

The proposal MUST include:

1. The operator workflow that fails or is materially worse with CLI + cron.
2. The plugin API surface and which existing CLI/service calls it wraps.
3. The reason the behavior cannot remain a shell adapter in `changebot-std`.
4. A safety plan for credentials, bounds, retries, transcript retention, and failure modes.

## Non-negotiable boundaries

- `changebot-core` remains deterministic and plugin-independent.
- Business logic stays in core planning and shell adapters, not in plugin handlers.
- Plugin handlers, if added, wrap existing CLI/service behavior or shell traits.
- CLI JSON remains the stable automation contract for cron, CI, and non-Hermes schedulers.
- Plugin-only capabilities must degrade to explicit unsupported-capability errors when absent.

## Revisit trigger

Revisit this decision after at least one real operator run records a UX or integration blocker in issue/spec form. Until then, implementation work should prioritize CLI/service reliability, adapter coverage, verification evidence, and forge-neutral ChangeRequest publishing paths.
