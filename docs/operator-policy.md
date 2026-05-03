# Changebot Operator Policy

This policy is the repo-local Hermes operating guide for running changebot from cron or another scheduler. It is intentionally forge-neutral and uses `ChangeRequest` terminology.

## Scope

Changebot automates two workflows:

1. Dependency updates: scan manifests, plan bounded updates, update branches or patch series, run checks, and prepare ChangeRequest drafts.
2. Code review: inspect ChangeRequest diffs, summarize intent and risk, produce bounded findings, suggest patches, and triage failing checks.

Hermes assists with synthesis and review reasoning only through validated shell effects. Deterministic planning remains in `changebot-core`.

## Cron entrypoints

Use the CLI first; do not require a Hermes plugin for routine operation.

```bash
changebot scan --root <repo> --max-depth 12 --max-manifests 256

changebot plan --input <plan-input.json>

changebot apply --plan <plan.json> --dry-run

changebot report --plan <plan.json>
```

Until concrete Git/forge/check clients are configured, `apply --execute` MUST use an explicit isolated worktree. Direct workspace mutation remains rejected.

## Hermes plugin decision

A Hermes plugin is intentionally deferred. Routine operation MUST use the CLI,
repo-local operator policy, Nickel-exported runtime policy, and Hermes cron
orchestration unless a future proposal documents a concrete UX or integration gap.

Do not require a plugin for scan, plan, apply, report, policy validation, or
isolated execution. If a future plugin is proposed, it should wrap existing
CLI/service behavior and must not move deterministic planning out of
`changebot-core`.

See [`docs/hermes-plugin-decision.md`](hermes-plugin-decision.md) for the
current decision record and revisit criteria.

## Dependency update grouping

Default grouping policy:

- Isolate security updates into their own ChangeRequest or patch series.
- Group routine patch and minor updates by ecosystem and manifest when the batch stays within configured bounds.
- Do not group major updates with routine updates.
- Ask Hermes to assess risk for every major update and every high-risk or unknown-risk update.
- Prefer small, reviewable batches over maximizing throughput.

Bounds:

- Maximum repositories per scheduled run: 16.
- Maximum manifests per repository: 64 for core planning; Cargo discovery may use a higher shell scan cap only when explicitly configured.
- Maximum update candidates per plan: 128.
- Maximum updates per group: 4.
- Maximum queued ChangeRequests per run: 16.
- Maximum repair attempts before escalation: 1 by default.

## Review tone

Human-facing text SHOULD be concise, factual, and evidence-backed.

Use this style:

- State what changed and why it matters.
- Separate deterministic findings from Hermes-assisted reasoning.
- Avoid speculation unless labeled as risk or uncertainty.
- Prefer forge-neutral wording: ChangeRequest, review comment, review summary, patch series.
- Do not mention GitHub-only terms unless a provider-specific adapter is explicitly in use.
- Keep comments actionable and bounded to one issue per comment.

Avoid this style:

- Broad praise or noisy commentary.
- Unbounded lists of low-confidence findings.
- Publishing low-confidence findings as inline comments.
- Claiming checks passed unless changebot has recorded check evidence.

## Verification expectations

Before publishing or recommending a ChangeRequest, changebot should record:

- Manifest paths and lockfile relationship discovered during scan.
- Planned update groups and reasons for isolation or batching.
- Commands requested by policy.
- Check outcomes, including command, exit code, and bounded stdout/stderr context.
- Hermes request purpose, bounded context size, response schema, and validation result when Hermes is used.

Preferred Rust verification commands for this repository:

```bash
nix develop -c cargo fmt --all
nix develop -c cargo test -p changebot-core
nix develop -c cargo test -p changebot-std
nix develop -c cargo test -p changebot
nix develop -c cargo check --workspace --all-targets
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo nextest run --workspace
openspec validate define-hermes-changebot-architecture --json
```

Run `nix flake check -L` before committing implementation slices that affect build, dependencies, CLI behavior, or Nix outputs.

## Escalation rules

Escalate instead of publishing when any of these are true:

- Required checks are absent, fail, or cannot be executed.
- A major, high-risk, or unknown-risk update lacks a valid Hermes risk assessment.
- Hermes returns malformed JSON, missing required fields, overlong fields, or unsupported patch/comment shapes.
- A diff, generated patch, review comment batch, or check log exceeds configured bounds.
- Inline review comments are requested but the forge lacks inline comment capability and summary fallback is disabled.
- A finding confidence is below the publication threshold.
- Repair attempts are exhausted.
- The shell cannot prove which repository, branch, or ChangeRequest an effect targets.

Escalation output should include the repository, affected manifests or files, reason, bounded evidence, and the safest suggested next action.

## ChangeRequest description template

Use this structure when Hermes drafts or rewrites a ChangeRequest description:

```markdown
## Summary

- <one to three bullets describing deterministic changes>

## Risk

- Level: <low|medium|high|unknown>
- Reason: <bounded evidence and Hermes assessment when applicable>

## Verification

- <check command>: <passed|failed|skipped with reason>

## Escalation

- <none, or exact reason human review is required>
```

The shell MUST validate generated descriptions before publication and MUST NOT publish if required sections are missing.

## Suggested Hermes cron prompt

```text
Run changebot for the configured repository using the repo-local operator policy in docs/operator-policy.md. Use changebot CLI JSON output as the source of truth. Keep actions bounded. Do not publish non-dry-run effects unless concrete shell clients and credentials are explicitly configured. Report scanned manifests, planned groups, verification evidence, escalations, and the next safest action.
```
