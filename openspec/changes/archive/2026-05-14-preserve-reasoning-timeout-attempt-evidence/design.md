## Context

The 2026-05-13 live Tile run used `config/changebot/tile-clankers-review-schedule-config.json` with GitHub discovery enabled, Clankers primary `openai-codex/gpt-5.5-codex`, and fallback `qwen36-local`. GitHub discovery/fetch succeeded and `review-hermes-requests.json` plus inline-anchor coverage were written. Process inspection showed the fallback Clankers/Qwen process running, but after timeout the final schedule artifacts contained:

- `status = "failed"`
- `failure_code = "config_error"`
- `error = "invalid policy `reasoning_cli.timeout`: Hermes command timed out"`
- `reasoning_attempts = []`
- `reasoning_report_path = null`

This is fail-closed, but insufficiently observable for operators.

## Goals / Non-Goals

**Goals:**
- Persist attempted primary/fallback metadata for timeout, nonzero exit, and validation failure paths.
- Preserve existing successful-attempt and dry-run attempt report behavior.
- Provide deterministic fake-provider coverage, not live provider-dependent tests.

**Non-Goals:**
- Changing provider routing policy or fallback order.
- Making Qwen/Codex responses faster or changing model prompts.
- Publishing review comments from failed reasoning runs.

## Decisions

### 1. Record attempts before accepting responses

**Choice:** create or update the attempt record when spawning a reasoning command, then finalize its status when the process exits, times out, or validates.

**Rationale:** timeout paths may not produce stdout/stderr JSON, so attempt identity must not depend on a successful report body.

**Implementation:** keep the attempt DTO bounded and reuse the existing `reasoning_attempts` schema; add/standardize timeout/nonzero/validation failure statuses only if not already present.

### 2. Always write a failed reasoning report after request extraction

**Choice:** once `review-hermes-requests.json` exists and at least one reasoning attempt starts, write `review-hermes-report.json` even when no response is accepted.

**Rationale:** schedule/report/dashboard artifacts need a stable artifact path for postmortem and cron dashboards.

### 3. Test with fake local commands

**Choice:** add fake reasoner fixtures that timeout or exit nonzero under Nix/test control.

**Rationale:** live Codex/Qwen availability is nondeterministic and must not gate CI.

## Risks / Trade-offs

- **Schema compatibility:** keep fields additive and preserve existing route fields.
- **Sensitive output:** failed attempts must bound/redact stdout/stderr and never persist credentials or raw environment.
- **Misleading counts:** accepted fallback counts must stay zero when a fallback was merely attempted and failed.
