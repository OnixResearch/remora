# Tile Clankers report-only schedule

This example is the first production-observer deployment shape for Tile: GitHub review discovery, Clankers reasoning, bounded JSON artifacts, and publication disabled.

## Config

Use the Nickel-authored config and exported JSON:

- `config/remora/tile-clankers-review-schedule-config.ncl`
- `config/remora/tile-clankers-review-schedule-config.json`

The config intentionally keeps:

- `publication.enabled = false`
- `reasoning.cli = "clankers"`
- `reasoning.binary = "../clankers/target/debug/clankers"`
- `reasoning.model = "openai-codex/gpt-5.3-codex"`
- `reasoning.provider = "openai-codex"`
- `reasoning.fallbacks = ["qwen36-local"]`
- `schedule.repositories[0].github.owner = "brittonr"`
- `schedule.repositories[0].github.repository = "tile"`
- `schedule.repositories[0].discover_open_change_requests = true`
- `schedule.repositories[0].discovery_limit = 4`
- `schedule.repositories[0].github.token_env = "REMORA_GITHUB_TOKEN"`

## Validate without provider or reasoning calls

```bash
cd <workspace>/remora
nix develop -c nickel export \
  config/remora/tile-clankers-review-schedule-config.ncl \
  > config/remora/tile-clankers-review-schedule-config.json
nix develop -c remora config lint \
  --input config/remora/tile-clankers-review-schedule-config.json \
  --kind review-schedule \
  --output /tmp/tile-clankers-config-lint.json
nix develop -c remora review-schedule \
  --config config/remora/tile-clankers-review-schedule-config.json \
  --state-dir /tmp/remora-tile-clankers-schedule \
  --dry-run
nix develop -c remora review-schedule status \
  --config config/remora/tile-clankers-review-schedule-config.json \
  --state-dir /tmp/remora-tile-clankers-schedule \
  --format text
```

`--dry-run` does not resolve `REMORA_GITHUB_TOKEN`, does not call GitHub, and does not run Clankers. It validates queue shape and writes root schedule/status artifacts.

## Production observer run

Install or build the adjacent Clankers checkout so `../clankers/target/debug/clankers` exists from `<workspace>/remora`. Authenticate Clankers with a ChatGPT Plus/Pro Codex OAuth account using `../clankers/target/debug/clankers auth login --provider openai-codex --account tile`, then run with `--provider openai-codex --model openai-codex/gpt-5.3-codex`. Also set `REMORA_GITHUB_TOKEN` to a read-only token with enough access to list/read Tile pull requests and checks. Then run:

```bash
CONFIG_PATH=/etc/remora/tile-clankers-review-schedule-config.json
STATE_DIR=/var/lib/remora/tile-clankers-review-schedule

remora review-schedule \
  --config "${CONFIG_PATH}" \
  --state-dir "${STATE_DIR}" \
  --execute \
  --reasoning-execute

remora review-schedule status \
  --config "${CONFIG_PATH}" \
  --state-dir "${STATE_DIR}" \
  --format text \
  --fail-on failed,provider_failure,child_review_failure,pre_run_failure
```

This remains report-only: it fetches open Tile change requests, runs bounded review orchestration with Clankers, and writes schedule/report/dashboard artifacts. It does not publish review comments or mutate Tile.

Use `--reasoning-execute` for dogfood proof. `--execute` without `--reasoning-execute` can still prove GitHub discovery/reporting, but it does not invoke Clankers reasoning and therefore cannot prove primary/fallback behavior.

## Self-proving reasoning evidence

Schedule artifacts expose two different fallback surfaces:

- Configured routing: `reasoning_cli`, `reasoning_provider`, `reasoning_model`, and `reasoning_fallbacks` show what the schedule is allowed to try.
- Actual attempt evidence: execute runs with Clankers reasoning write `reasoning_report_path`, ordered `reasoning_attempts`, and `reasoning_accepted_attempt_index` into the root schedule run entry and `runs/*/review-schedule-item.json`.
- Native status/rollup proof: `review-schedule status --format json` and `review-schedule-rollup.json` aggregate `reasoning_attempt_count`, `reasoning_primary_attempt_count`, `reasoning_fallback_attempt_count`, `reasoning_accepted_primary_count`, and `reasoning_accepted_fallback_count`.

A dry-run may show configured fallbacks while `reasoning_attempts` is empty because no reasoning CLI was invoked. Treat accepted primary/fallback counts as evidence that a route was actually accepted, not merely configured.

For the proven Tile/Clankers dogfood profile, a healthy primary-only run should include:

```json
{
  "health": "ok",
  "reasoning_attempt_count": 1,
  "reasoning_primary_attempt_count": 1,
  "reasoning_fallback_attempt_count": 0,
  "reasoning_accepted_primary_count": 1,
  "reasoning_accepted_fallback_count": 0
}
```

## Operator-stint receipt closeout

After a live dogfood run, close the operator evidence loop by writing operator-stint receipts into the same schedule state directory. This clears `operator_status.missing_receipts` and gives future status checks a durable verification/commit/push receipt trail.

```bash
cd <workspace>/remora
HEAD_HASH=$(git rev-parse HEAD)

remora operator-stint sample \
  --output "${STATE_DIR}/operator-stint-input.json" \
  --id "tile-clankers-self-proving-$(date -u +%Y%m%dT%H%M%SZ)" \
  --forge plain-git \
  --owner local \
  --repo-name remora \
  --branch main \
  --head-ref "${HEAD_HASH}" \
  --pushed-remote origin \
  --pushed-ref main \
  --objective "persist operator receipts for Tile Clankers self-proving dogfood" \
  --verification-command "review-schedule execute+reasoning succeeded; status asserts primary accepted and fallback unused" \
  --next-step "select the next OpenSpec change or external dogfood target"

remora operator-stint \
  --input "${STATE_DIR}/operator-stint-input.json" \
  --state-dir "${STATE_DIR}" \
  --execute \
  > "${STATE_DIR}/operator-stint-write-report.json"

remora review-schedule status \
  --config "${CONFIG_PATH}" \
  --state-dir "${STATE_DIR}" \
  --format json \
  > "${STATE_DIR}/review-schedule-status-with-operator.json"
```

`review-schedule status` also refreshes `${STATE_DIR}/review-schedule-last-status.json` for later dashboard/status consumers.

Expected closeout fields:

- `operator_status.missing_receipts = false`
- `operator_status.dirty_state = "clean"`
- `operator_status.verification_status = "success"`
- `operator_status.commit_status = "success"`
- `operator_status.push_status = "success"`
- `reasoning_primary_attempt_count = 1`
- `reasoning_fallback_attempt_count = 0`
- `reasoning_accepted_primary_count = 1`
- `reasoning_accepted_fallback_count = 0`

Expected receipt files in `${STATE_DIR}`:

- `operator-stint.json`
- `repo-resume.json`
- `verification-receipts.json`
- `delegation-receipts.json`
- `post-run-review.json`
- `operator-stint-write-report.json`
- `review-schedule-last-status.json`
