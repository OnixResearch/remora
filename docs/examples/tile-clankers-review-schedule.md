# Tile Clankers report-only schedule

This example is the first production-observer deployment shape for Tile: GitHub review discovery, Clankers reasoning, bounded JSON artifacts, and publication disabled.

## Config

Use the Nickel-authored config and exported JSON:

- `config/changebot/tile-clankers-review-schedule-config.ncl`
- `config/changebot/tile-clankers-review-schedule-config.json`

The config intentionally keeps:

- `publication.enabled = false`
- `reasoning.cli = "clankers"`
- `reasoning.binary = "scripts/clankers-from-hermes-env.sh"`
- `reasoning.model = "openai/gpt-4o"`
- `reasoning.provider = "openai"`
- `schedule.repositories[0].github.owner = "brittonr"`
- `schedule.repositories[0].github.repository = "tile"`
- `schedule.repositories[0].discover_open_change_requests = true`
- `schedule.repositories[0].discovery_limit = 4`
- `schedule.repositories[0].github.token_env = "CHANGEBOT_GITHUB_TOKEN"`

## Validate without provider or reasoning calls

```bash
cd /home/brittonr/git/changebot
nix develop -c nickel export \
  config/changebot/tile-clankers-review-schedule-config.ncl \
  > config/changebot/tile-clankers-review-schedule-config.json
nix develop -c changebot config lint \
  --input config/changebot/tile-clankers-review-schedule-config.json \
  --kind review-schedule \
  --output /tmp/tile-clankers-config-lint.json
nix develop -c changebot review-schedule \
  --config config/changebot/tile-clankers-review-schedule-config.json \
  --state-dir /tmp/changebot-tile-clankers-schedule \
  --dry-run
nix develop -c changebot review-schedule status \
  --config config/changebot/tile-clankers-review-schedule-config.json \
  --state-dir /tmp/changebot-tile-clankers-schedule \
  --format text
```

`--dry-run` does not resolve `CHANGEBOT_GITHUB_TOKEN`, does not call GitHub, and does not run Clankers. It validates queue shape and writes root schedule/status artifacts.

## Production observer run

Install or build the adjacent Clankers checkout so `../clankers/target/debug/clankers` exists from `/home/brittonr/git/changebot`. The configured wrapper `scripts/clankers-from-hermes-env.sh` sources `../../.hermes/.env` without printing values, then execs the adjacent Clankers binary. Configure OpenAI credentials there, for example `OPENAI_API_KEY`, or use provider-scoped Clankers OpenAI auth for `--provider openai --model openai/gpt-4o`. Also set `CHANGEBOT_GITHUB_TOKEN` to a read-only token with enough access to list/read Tile pull requests and checks. Then run:

```bash
CONFIG_PATH=/etc/changebot/tile-clankers-review-schedule-config.json
STATE_DIR=/var/lib/changebot/tile-clankers-review-schedule

changebot review-schedule \
  --config "${CONFIG_PATH}" \
  --state-dir "${STATE_DIR}" \
  --execute

changebot review-schedule status \
  --config "${CONFIG_PATH}" \
  --state-dir "${STATE_DIR}" \
  --format text \
  --fail-on failed,provider_failure,child_review_failure,pre_run_failure
```

This remains report-only: it fetches open Tile change requests, runs bounded review orchestration with Clankers, and writes schedule/report/dashboard artifacts. It does not publish review comments or mutate Tile.
