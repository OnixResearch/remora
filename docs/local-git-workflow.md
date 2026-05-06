# Local Git repository workflow

Changebot supports repositories that are not backed by a forge by using the plain Git capability model.

## Configuration shape

Use `ForgeCapabilities::plain_git()` / `forge_capabilities: plain_git` semantics with:

- `update_policy.publication_mode = PatchSeries`
- `publication.enabled = false`
- at least one required check command

Plain Git repositories intentionally do not configure Forgejo, Gitea, GitHub, provider discovery, provider credentials, or change-request publication.

## Artifact flow

A guarded local run should use an isolated worktree:

```text
changebot plan --input plan-input.json --config operator-config.json
changebot apply --plan plan.json --execute --root <repo> --isolated-worktree <path> --base-ref HEAD
```

The apply report is the manual-review handoff. It preserves:

- branch name prepared in the isolated worktree
- workspace changed-file summary and diff stat
- successful required-check command receipts
- prepared local Git commit evidence for patch-series/manual-review runs
- patch-series artifact commands for offline review

If a push is desired, it must be explicit:

```text
changebot apply --plan plan.json --execute --root <repo> --isolated-worktree <path> --push-remote <configured-remote-name>
```

`--push-remote` only accepts a configured remote name, not a URL. The runner verifies the pushed `refs/heads/<prepared-branch>` after `git push` before recording pushed-ref evidence.

## Fail-closed behavior

If a plain Git config requests provider publication, Changebot returns a stable `missing-forge-capability` policy failure and preserves local artifacts for manual review. It must not attempt provider discovery, provider credentials, review fetch, or provider publication for Git-only configs.
