## Context

The repository already has a Rust workspace split into `changebot-core`, `changebot-std`, and the root binary. This change records the intended product architecture before adding updater and review logic. The user explicitly wants a Hermes-powered bot that is not GitHub-only, follows FCIS and Tiger Style, and can expand from Dependabot-style dependency updates into CodeRabbit-style code review.

## Goals / Non-Goals

**Goals:**

- Make the default architecture CLI/service-first, with Hermes cron and skills as orchestration.
- Keep `changebot-core` deterministic, bounded, and testable without side effects.
- Support multiple forges through neutral interfaces and adapter conformance tests.
- Model dependency update, code review, and CI triage as first-class change automation workflows.
- Use Hermes for reasoning-heavy update and review work rather than simple deterministic parsing.
- Leave room for a later Hermes plugin without coupling the product to plugin APIs now.

**Non-Goals:**

- Build a hosted SaaS in the initial architecture.
- Make GitHub the canonical domain model.
- Put package-manager network access, Git operations, forge APIs, or Hermes requests in `changebot-core`.
- Require a plugin before the CLI/service proves the workflow.
- Clone any one hosted review product's exact forge-specific UX or data model.

## Decisions

### 1. CLI/service first, plugin later

**Choice:** `changebot` SHALL be implemented as a standalone Rust CLI/service first. Hermes cron and skills SHALL orchestrate it. A Hermes plugin MAY be added later for dashboard/UI/tool integration.

**Rationale:** A CLI/service can run locally, in CI, in cron, or under any scheduler. It also keeps the product useful outside one Hermes deployment mode. Plugins are valuable for first-class UX, but premature plugin coupling would make core updater behavior harder to test and reuse.

**Alternative:** Build a Hermes plugin first. Rejected because plugin APIs should not become the product's business-logic boundary.

### 2. Functional core, imperative shell

**Choice:** `changebot-core` owns pure domain types and planning functions. It returns decisions and effects as data. `changebot-std` interprets those effects and performs filesystem, Git, network, forge, package-manager, wall-clock, scheduler, and Hermes operations.

**Rationale:** This follows FCIS and Tiger Style. It makes core behavior deterministic and enables exhaustive valid/invalid-path tests without mocks.

**Alternative:** Let adapters call into business logic directly while performing I/O. Rejected because it would entangle package ecosystems, forges, and agent workflows.

### 3. Forge-neutral domain model

**Choice:** Core APIs SHALL use neutral names such as `Forge`, `RepositoryRef`, `BranchName`, `ChangeRequest`, `ChangeRequestId`, `ReviewThread`, and `PatchSeries`. GitHub-specific names such as pull request labels may appear only in adapter mapping layers.

**Rationale:** GitHub, GitLab, Forgejo/Gitea, and patch/email workflows have overlapping but non-identical concepts. A neutral model prevents GitHub assumptions from leaking into planning.

**Alternative:** Use GitHub's pull-request model as the universal API. Rejected because it would make non-GitHub behavior second-class.

### 4. Hermes is an effect, not a core dependency

**Choice:** The core MAY emit `AskHermes`-style effect descriptions containing explicit prompts, bounded context, and expected response schemas. The shell performs actual Hermes calls and validates responses before feeding results back to the core.

**Rationale:** Hermes should help with release-note synthesis, risk assessment, failing-check repair, update grouping, diff review, CI triage, suggested patches, and human-facing descriptions. The deterministic core should remain independent of model behavior.

**Alternative:** Call Hermes directly from planning functions. Rejected because model calls are nondeterministic and effectful.

### 5. Change automation workflows

**Choice:** `changebot-core` SHALL model workflows such as dependency updates, code review, CI failure triage, and security patching as neutral planning inputs and effect descriptions. Dependency updates are the first producer of changes; code review is the first consumer/evaluator of arbitrary change requests.

**Rationale:** Dependabot and CodeRabbit-style behavior share the same infrastructure: observe repository state, plan bounded work, ask Hermes for reasoning-heavy analysis, run checks, and publish neutral forge effects. Treating them as workflows avoids building two products with duplicate scheduling, forge, Hermes, and policy layers.

**Alternative:** Keep `changebot` narrowly scoped to dependency updates and create a separate review bot later. Rejected because it would duplicate forge adapters and make cross-workflow behavior such as "review my generated dependency update" harder to reason about.

### 6. Bounded batches and explicit policies

**Choice:** Scheduling, repository count, manifest count, updates per run, review files, review hunks, review comments, retries, diff size, release-note context, CI log context, and repair attempts SHALL have explicit configured bounds.

**Rationale:** Dependency bots can create large amounts of work. Tiger Style requires bounded loops, queues, and retries with fail-fast errors when limits are exceeded.

**Alternative:** Rely on package manager or forge defaults. Rejected because hidden defaults drift and can create noisy or unsafe automation.

### 7. Nickel only for external operator policy

**Choice:** Repo-local Nickel files SHALL define typed, mergeable operator policy for bounds presets, grouping, forge capability assumptions, review tone, escalation thresholds, and verification gates. The CLI SHALL consume exported JSON and validate it again in Rust before planning.

**Rationale:** Nickel is a good fit for environment/project configuration, defaults, and policy composition. Keeping `changebot-core` independent preserves `no_std`, deterministic planning, and fail-closed typed validation for untrusted Hermes or shell data.

**Alternative:** Use Nickel for core planning invariants or Hermes response schemas. Rejected because those checks must remain close to the FCIS boundary in Rust and be covered by core invalid-path tests.

## Risks / Trade-offs

**Neutral model underfits a forge** → Adapter-specific extensions can be carried in opaque metadata, but planning decisions must depend only on neutral capabilities.

**Hermes output is nondeterministic** → Treat Hermes responses as untrusted shell inputs. Validate schemas, preserve transcripts/evidence, and fall back to human review on ambiguity.

**CLI-first delays polished Hermes UX** → Keep plugin integration as an explicit future capability once workflow pain appears.

**Multiple ecosystems expand scope** → Start with one ecosystem adapter, but require the core architecture to avoid ecosystem-specific coupling.

**Code review can become noisy** → Use confidence thresholds, severity policies, comment count bounds, summary-only modes, and human escalation before publishing automated review comments.

## Validation Plan

- OpenSpec helper verifies this change has proposal, delta specs, design, and tasks.
- Future implementation must add unit tests for pure planning and invalid policy inputs.
- Future adapters must add contract tests for forge capability mapping.
- Future Hermes shell code must test malformed, missing, and over-limit responses.
- Future review workflows must test oversized diffs, unsupported inline-comment capabilities, low-confidence findings, and repair-attempt exhaustion.
