## Context

Recent Tile dogfood runs prove that schedule artifacts expose configured reasoning selection (`clankers`, `openai-codex/gpt-5.5-codex`, `qwen36-local`). That is enough to audit routing configuration, but not enough to prove runtime fallback behavior after provider failure.

## Goals / Non-Goals

**Goals:**
- Add bounded, additive artifact fields for reasoning attempt/result evidence.
- Support dry-run, primary success, fallback success, and all-attempts-failed cases.
- Keep attempt evidence useful for schedule dashboards and cron status without log scraping.

**Non-Goals:**
- No new reasoning provider or fallback profile.
- No publication behavior change beyond preserving existing fail-closed gates.
- No raw prompt/provider transcript capture in schedule artifacts.

## Decisions

### 1. Attempt evidence belongs at the shell/report boundary

**Choice:** Model attempt evidence in `changebot-std` reasoning execution/report DTOs and project compact summaries into schedule artifacts.
**Rationale:** Attempts are shell-side effects; `changebot-core` should remain deterministic and should not know provider process details.
**Alternative:** Store only raw execution logs. Rejected because operators need stable machine-readable fields and logs risk leaking unbounded data.

### 2. Preserve configured route fields separately

**Choice:** Keep existing `reasoning_cli`, `reasoning_provider`, `reasoning_model`, and `reasoning_fallbacks` fields, then add attempt/result fields.
**Rationale:** Existing dashboards and tests rely on configured route visibility. Runtime attempts answer a different question.

### 3. Use stable failure codes and bounded snippets only if already safe

**Choice:** Attempt evidence should contain status and failure codes; if messages are included, they must be bounded/redacted and never include prompt/raw output.
**Rationale:** Cron routing should not parse provider-specific prose, and artifacts must remain secret-safe.

## Risks / Trade-offs

**Artifact compatibility** → Additive fields only; keep existing fields unchanged.

**Provider-specific errors** → Normalize to stable failure codes while preserving detailed diagnostics only in existing bounded error paths.

**Testability** → Use fake reasoning commands/fixtures to force primary failure and fallback success/failure without tokens or provider calls.
