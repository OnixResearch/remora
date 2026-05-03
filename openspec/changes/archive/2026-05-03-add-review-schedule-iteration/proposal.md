## Why

Review orchestration can process one input or one provider change request per invocation. Hermes cron needs a scheduler-friendly entrypoint that iterates a bounded configured queue of repositories/change requests, prevents overlapping runs, and prunes old run artifacts without deleting evidence unpredictably.

## What Changes

- Add explicit operator config for scheduled review repositories and change-request ids.
- Add a bounded `review-schedule` CLI that creates a lock, iterates configured work into per-run state directories, writes a top-level schedule report, and applies retention cleanup.
- Keep provider calls explicit and shell-only; dry-run validates schedule/lock/retention without fetching providers.

## Scope

In scope: single-process lockfile safety, bounded configured queue iteration, fixed artifact paths, retention by count, docs/spec/tests.

Out of scope: daemonization, distributed locks, provider discovery of all open change requests, cross-provider secret storage, recursive cron scheduling.

## Verification

Run focused CLI tests, package tests, workspace check/clippy/nextest, OpenSpec validation/archive, diff checks, and `nix flake check -L`.
