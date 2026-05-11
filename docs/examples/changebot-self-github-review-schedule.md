# Changebot self GitHub report-only schedule

This example is the repeatable self-dogfood schedule for `brittonr/changebot`: GitHub review discovery, Clankers reasoning defaults, bounded JSON artifacts, and publication disabled.

## Config

Use the Nickel-authored config and exported JSON:

- `config/changebot/changebot-self-github-review-schedule-config.ncl`
- `config/changebot/changebot-self-github-review-schedule-config.json`

The config intentionally keeps:

- `publication.enabled = false`
- `reasoning.cli = "clankers"`
- `reasoning.binary = "../clankers/target/debug/clankers"`
- `reasoning.model = "openai-codex/gpt-5.3-codex"`
- `reasoning.provider = "openai-codex"`
- `schedule.repositories[0].github.owner = "brittonr"`
- `schedule.repositories[0].github.repository = "changebot"`
- `schedule.repositories[0].discover_open_change_requests = true`
- `schedule.repositories[0].discovery_limit = 4`
- `schedule.repositories[0].github.token_env = "CHANGEBOT_GITHUB_TOKEN"`

## Validate without provider or reasoning calls

```bash
cd /home/brittonr/git/changebot
nix develop -c nickel export \
  config/changebot/changebot-self-github-review-schedule-config.ncl \
  > config/changebot/changebot-self-github-review-schedule-config.json
nix develop -c changebot config lint \
  --input config/changebot/changebot-self-github-review-schedule-config.json \
  --kind review-schedule \
  --output /tmp/changebot-self-github-config-lint.json
nix develop -c changebot review-schedule \
  --config config/changebot/changebot-self-github-review-schedule-config.json \
  --state-dir /tmp/changebot-self-github-schedule \
  --dry-run
nix develop -c changebot review-schedule status \
  --config config/changebot/changebot-self-github-review-schedule-config.json \
  --state-dir /tmp/changebot-self-github-schedule \
  --format text
```

`--dry-run` does not resolve `CHANGEBOT_GITHUB_TOKEN`, does not call GitHub, and does not run Clankers. It validates queue shape and writes root schedule/status artifacts.

## Self-PR dogfood run

Create or reuse a small Changebot pull request, then run discovery and review planning against the real GitHub repository while keeping publication disabled:

```bash
CONFIG_PATH=config/changebot/changebot-self-github-review-schedule-config.json
STATE_DIR=/tmp/changebot-self-github-review-schedule

CHANGEBOT_GITHUB_TOKEN="$(gh auth token)" \
  changebot review-schedule \
    --config "${CONFIG_PATH}" \
    --state-dir "${STATE_DIR}" \
    --execute \
    --hermes-dry-run

changebot review-schedule status \
  --config "${CONFIG_PATH}" \
  --state-dir "${STATE_DIR}" \
  --format text \
  --fail-on failed,provider_failure,child_review_failure,pre_run_failure
```

This remains report-only: it fetches open Changebot pull requests, validates bounded review orchestration, writes schedule/report/dashboard artifacts, and does not publish review comments or mutate GitHub beyond the PR you explicitly created for dogfood.
