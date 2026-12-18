## Implementation

- [x] Add OpenSpec requirements for the CLI publish workflow.
- [x] Implement `publish` CLI command with bounded JSON input and explicit dry-run/execute modes.
- [x] Wire execute mode to Forgejo/Gitea transport and keep dry-run token-free.
- [x] Add CLI tests for dry-run success and fail-closed invalid paths.
- [x] Update operator docs/help for publish workflow.
- [x] Run verification, mark tasks complete, and archive the change.
