## Why

Scheduled review currently requires every change request id to be hand-listed. Operators need an explicit, bounded way to populate scheduled review queues from provider open change requests without turning Changebot into an ambient discovery daemon.

## What Changes

- Add optional per-repository scheduled review discovery for open change requests.
- Keep discovery provider-shell-only, explicit, filtered by configured base branch, and paginated/bounded by operator policy.
- Preserve dry-run safety: dry-run validates discovery config and writes planned artifacts without resolving tokens or calling providers.

## Impact

- **Files**: `src/cli.rs`, provider adapters, Nickel config/schema, docs, and code-review/forge specs.
- **APIs**: Operator config gains explicit schedule discovery fields.
- **Testing**: Adapter request/parse tests, schedule validation/dry-run/execute tests, Nickel export, OpenSpec validation, Rust checks.
