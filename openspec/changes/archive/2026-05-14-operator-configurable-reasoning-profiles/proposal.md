## Why

The live Tile run proved Qwen3.6 can be an accepted Clankers reasoning route, but the useful Qwen settings are still encoded as a built-in fallback profile. Operators need to promote Qwen to primary, keep Codex primary with Qwen fallback, or add token-free fake reasoners without patching Rust.

## What Changes

- Add a Nickel/Rust operator-configured reasoning profile catalog.
- Let `reasoning.profile` and `reasoning.fallbacks[]` select entries from that catalog.
- Preserve existing `qwen36-local` compatibility while making profile details operator-visible.
- Add token-free profile fixtures for accepted/failing reasoner paths.

## Impact

- **Config**: `config/changebot/schema.ncl`, operator configs, and config lint validation.
- **Shell**: `review-schedule` reasoning config resolution.
- **Testing**: token-free fake reasoner tests for accepted, timeout/nonzero, and invalid response paths.
