# Remora self GitHub report-only schedule

This example is the repeatable self-dogfood schedule for `OnixResearch/remora`: GitHub review discovery, Clankers reasoning defaults, bounded JSON artifacts, and publication disabled.

## Config

Use the Nickel-authored config and exported JSON:

- `config/remora/remora-self-github-review-schedule-config.ncl`
- `config/remora/remora-self-github-review-schedule-config.json`

The config intentionally keeps:

- `publication.enabled = false`
- `reasoning.cli = "clankers"`
- `reasoning.binary = "../clankers/target/debug/clankers"`
- `reasoning.model = "openai-codex/gpt-5.3-codex"`
- `reasoning.provider = "openai-codex"`
- `reasoning.fallbacks = ["qwen36-local"]`
- `schedule.repositories[0].github.owner = "OnixResearch"`
- `schedule.repositories[0].github.repository = "remora"`
- `schedule.repositories[0].discover_open_change_requests = true`
- `schedule.repositories[0].discovery_limit = 4`
- `schedule.repositories[0].github.token_env = "REMORA_GITHUB_TOKEN"`

## Validate without provider or reasoning calls

```bash
cd <workspace>/remora
nix develop -c nickel export \
  config/remora/remora-self-github-review-schedule-config.ncl \
  > config/remora/remora-self-github-review-schedule-config.json
nix develop -c remora config lint \
  --input config/remora/remora-self-github-review-schedule-config.json \
  --kind review-schedule \
  --output /tmp/remora-self-github-config-lint.json
nix develop -c remora review-schedule \
  --config config/remora/remora-self-github-review-schedule-config.json \
  --state-dir /tmp/remora-self-github-schedule \
  --dry-run
nix develop -c remora review-schedule status \
  --config config/remora/remora-self-github-review-schedule-config.json \
  --state-dir /tmp/remora-self-github-schedule \
  --format text
```

`--dry-run` does not resolve `REMORA_GITHUB_TOKEN`, does not call GitHub, and does not run Clankers. It validates queue shape and writes root schedule/status artifacts.

## Self-PR dogfood run

Create or reuse a small Remora pull request, then run discovery and review planning against the real GitHub repository while keeping publication disabled:

```bash
CONFIG_PATH=config/remora/remora-self-github-review-schedule-config.json
STATE_DIR=/tmp/remora-self-github-review-schedule

# Set REMORA_GITHUB_TOKEN in the environment to a read-only GitHub token first.
remora review-schedule \
    --config "${CONFIG_PATH}" \
    --state-dir "${STATE_DIR}" \
    --execute \
    --reasoning-dry-run

remora review-schedule status \
  --config "${CONFIG_PATH}" \
  --state-dir "${STATE_DIR}" \
  --format text \
  --fail-on failed,provider_failure,child_review_failure,pre_run_failure
```

This remains report-only: it fetches open Remora pull requests, validates bounded review orchestration, writes schedule/report/dashboard artifacts, and does not publish review comments or mutate GitHub beyond the PR you explicitly created for dogfood.
