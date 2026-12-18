## Context

`changebot-core` has `HermesRequest`, `HermesResponse`, and purpose-aware validation. `changebot-std::shell::HermesClient` is currently implemented only by test/noop clients. The correct FCIS boundary is a shell adapter that invokes Hermes and validates untrusted output before returning observations.

## Goals / Non-Goals

**Goals:**
- Keep `changebot-core` pure/no_std.
- Execute Hermes through an explicit shell client with bounded prompt, attempts, stdout/stderr, and timeout.
- Require Hermes to return typed JSON matching Changebot's existing response enum and validate it against request purpose.
- Provide a cron-safe CLI command for one saved `HermesRequest`.

**Non-Goals:**
- No Hermes plugin.
- No autonomous repair loop or multi-effect orchestration in this slice.
- No credentials or model/provider defaults persisted in Changebot.

## Decisions

### 1. Hermes CLI as first concrete transport

**Choice:** Invoke `hermes --oneshot <prompt>` from `changebot-std`, with optional explicit model/provider overrides.
**Rationale:** This matches the project decision to prefer CLI/service + Hermes cron/skill before plugin work.
**Alternative:** Call provider APIs directly; rejected because it bypasses Hermes policy/model routing and duplicates Hermes configuration.

### 2. Externally tagged JSON response

**Choice:** The prompt requires JSON matching Changebot's serde enum shape, e.g. `{ "RiskAssessment": { ... } }`.
**Rationale:** Existing validators already bind purpose to response variant and enforce content bounds.
**Alternative:** Free-form text; rejected because it cannot safely feed publication/review paths.

### 3. Bounded command runner seam

**Choice:** Implement a small command-runner trait so tests can verify invocation/validation without launching Hermes.
**Rationale:** Keeps tests deterministic and prevents network/model dependency.

## Risks / Trade-offs

- Hermes may ignore the JSON instruction. Mitigation: fail closed on parse/validation errors and expose raw output only as bounded data.
- Long-running model calls can hang. Mitigation: real runner enforces a timeout and output caps.
- `--oneshot` output shape may change. Mitigation: command is configurable and tested at the shell seam; no core changes depend on Hermes CLI internals beyond final stdout text.
