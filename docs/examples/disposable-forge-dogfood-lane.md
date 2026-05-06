# Disposable forge dogfood lane

`disposable-forge-dogfood` is the guarded bridge between local Changebot execution receipts and a live Forgejo/Gitea/GitHub draft-change-request publication attempt.

The lane is intentionally evidence-first:

1. consume an `apply --execute` report that already prepared a commit and pushed a branch,
2. prove bounded checks succeeded,
3. prove provider publication prerequisites match a disposable target,
4. write JSON receipts for each stage,
5. publish only when the lane is ready.

## Safety contract

Use only repositories whose owner or repository name contains an explicit disposable marker such as `dogfood` or `disposable`. The lane also requires an allowlisted provider API base URL. Execute mode is blocked unless `--allow-provider-mutation` is supplied; dry-run mode never needs a token and uses the same publication preflight with a dry-run forge client.

Never put token values in config. Use a `token_env` name only, for example `CHANGEBOT_FORGEJO_DOGFOOD_TOKEN`, and keep the value outside Changebot artifacts.

## Token-free smoke

Run the local harness:

```sh
cargo build --bin changebot
OUT_DIR=target/disposable-forge-dogfood-lane \
  scripts/check-disposable-forge-dogfood-lane.sh
```

The harness writes:

- `input-config.json`
- `git-preparation.json`
- `pushed-ref.json`
- `checks.json`
- `provider-readiness.json`
- `publication-result.json` for dry-run readiness
- `publication-block.json` for execute-without-mutation-flag readiness
- `final-status.json`

The Nix check `.#checks.$system.disposable-forge-dogfood-lane` runs the same token-free harness.

## Live disposable provider run

After creating a disposable target on the provider and setting the token outside artifacts:

```sh
changebot disposable-forge-dogfood \
  --execute \
  --allow-provider-mutation \
  --lane-config lane.json \
  --config operator.json \
  --execution-report apply-report.json \
  --state-dir state/disposable-forge-dogfood
```

If any readiness evidence is missing, the command writes `publication-block.json` and exits successfully with a blocked status instead of calling the provider.
