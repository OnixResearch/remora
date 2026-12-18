## Why

Changebot can prepare local commit evidence in isolated worktrees, but operators need an explicit path to back ChangeRequest drafts with pushed Git refs before provider publication.

## What Changes

- Add an opt-in guarded Git push path for `apply --execute`.
- Keep push disabled by default and require an explicit remote.
- Include pushed-ref evidence in execution reports and prepared ChangeRequest drafts.
- Preserve cleanup-on-failure and bounded-output behavior.

## Impact

- **Files**: `changebot-std` command execution, root CLI, operator docs, dependency-update specs.
- **Testing**: Real local bare-remote fixture plus fail-closed invalid-path tests and standard workspace checks.
