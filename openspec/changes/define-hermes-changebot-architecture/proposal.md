## Why

`changebot` needs a durable product architecture before implementation grows around one forge, one package manager, or one Hermes integration mode. The goal is a forge-agnostic change automation bot whose first workflows are Dependabot-like dependency updates and CodeRabbit-like code review / CI triage. It uses Hermes where agents are useful, while preserving a deterministic Rust core that can be tested without network, filesystem, wall-clock, forge APIs, or Hermes calls.

## What Changes

- **Architecture boundary:** Define `changebot-core` as the functional core and `changebot-std` as the imperative shell.
- **Forge agnosticism:** Require neutral repository/change-request abstractions before adding GitHub, GitLab, Forgejo/Gitea, or patch/email adapters.
- **Dependency updates:** Specify manifest discovery, update planning, risk classification, batching, and check policy as pure planning data.
- **Code review:** Specify CodeRabbit-style diff review, review comments, suggested patches, and CI failure triage as bounded workflow planning data.
- **Hermes orchestration:** Treat cron, skills, and optional plugins as orchestration layers around the CLI/service, not as business logic.
- **Tiger Style / FCIS:** Capture bounded execution, injected time/config, explicit effect descriptions, and invalid-path testing requirements.

## Capabilities

### New Capabilities

- `architecture`: Compiler-enforced functional-core / imperative-shell boundaries.
- `dependency-updates`: Forge-neutral update planning and check selection.
- `code-review`: Forge-neutral review planning, findings, comments, suggested patches, and CI failure triage.
- `forge-integration`: Replaceable forge adapters for opening, reviewing, and updating change requests.
- `hermes-orchestration`: Scheduled and operator-driven Hermes workflows around `changebot`.

## Scope

### In Scope

- Define the architecture and OpenSpec requirements for initial implementation.
- Require CLI/service-first operation with cron and skills as the first Hermes integration path.
- Preserve an explicit path to a future Hermes plugin when first-class UI/tooling becomes justified.
- Specify non-GitHub forge support from the start.
- Expand the product model from dependency updates to change automation workflows without weakening the FCIS boundary.

### Out of Scope

- Implementing adapters or update algorithms in this change.
- Registering live Hermes cron jobs.
- Creating forge credentials, webhooks, or hosted services.
- Defining every ecosystem parser in detail beyond initial adapter expectations.
- Implementing real code review heuristics, forge review APIs, or Hermes prompts in this specification slice.

## Impact

- **Files:** Adds OpenSpec project configuration and an active change package under `openspec/`.
- **APIs:** Future Rust APIs will be shaped around workflow plans, effect descriptions, neutral forge/review types, and explicit options structs.
- **Dependencies:** No immediate runtime dependencies.
- **Testing:** Verify with OpenSpec helper validation and later with unit/property tests for core planning plus adapter contract tests.
