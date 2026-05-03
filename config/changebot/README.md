# Changebot Nickel policy

- `schema.ncl` defines the closed operator policy contract.
- `default.ncl` is the repo-local default policy.

Export for runtime use:

```bash
nickel export config/changebot/default.ncl > /tmp/changebot-config.json
changebot config --input /tmp/changebot-config.json
```

The Rust CLI validates exported JSON again before using it. The default policy keeps provider publication disabled with `publication.provider = null` and `publication.forgejo = null`; enabling Forgejo/Gitea publication requires explicit provider configuration and a token environment variable name.

When enabling Forgejo/Gitea publication, set only the environment variable name
in Nickel, for example `token_env = "CHANGEBOT_FORGE_TOKEN"`. Keep the token
value in the runtime environment and out of Nickel, exported JSON, execution
reports, logs, and docs. Run `changebot apply --dry-run` first, then use guarded
`apply --execute --isolated-worktree <path>` only after inspecting the execution
plan and saving the apply JSON output. Add `--push-remote <configured-remote>`
only when the branch should be pushed before publication; Changebot does not
infer remotes. Run `changebot publish --dry-run` against that saved report
before `changebot publish --execute`. Prepared ChangeRequests should be
published only from reports that include successful check, commit, and bounded
changed-file evidence.
