## Why

Top-level reasoning CLI defaults let cron choose Hermes or Clankers globally, but scheduled review queues often cover repositories with different risk, model, or tool-surface needs. Operators need a bounded per-repository override so one scheduled repository can use Clankers while another keeps the top-level Hermes default without duplicating cron jobs or mutating global policy.

## What Changes

- Add optional per-scheduled-repository reasoning overrides for `cli`, `binary`, model/provider/toolsets, and execution caps.
- Preserve top-level `reasoning` as the default and use repository override only for that scheduled item.
- Validate all overrides through the same Rust command-template/bounds checks before any provider token lookup or reasoning process spawn.
- Document Nickel and JSON usage for mixed Hermes/Clankers scheduled queues.

## Impact

- **Files**: `src/cli.rs`, `config/changebot/*.ncl`, docs, hermes-orchestration spec.
- **APIs**: Operator config JSON gains nullable `schedule.repositories[].reasoning`.
- **Testing**: Unit tests for effective override selection and fail-closed validation; Nickel export and config validation.
