## Why

GitHub review input already maps provider check failures into neutral CI failure observations, but Forgejo/Gitea review input still returns an empty CI failure list. Scheduled review runs need equivalent bounded CI triage across supported provider families.

## What Changes

- Add bounded Forgejo/Gitea commit status retrieval during provider-backed review input fetch.
- Map failed/error status contexts into neutral `CheckFailureObservation` values for core review/Hermes triage.
- Fail closed on missing head SHA, malformed responses, oversized status arrays, or oversized excerpts.
- Update docs/specs and tests for Forgejo/Gitea check/status parity.

## Out of Scope

- Full provider log artifact downloads.
- Forgejo Actions-specific task logs.
- Inline review comments or provider-specific status semantics in `changebot-core`.

## Verification

Run focused Forgejo tests, workspace checks, OpenSpec validation, and `nix flake check -L`.
