# Remora Nickel policy

- `schema.ncl` defines the closed operator policy contract.
- `default.ncl` is the repo-local default policy.
- `pipeline-schema.ncl` defines typed/contracted radar pipeline config generation for repeated operator fixture wiring.
- `pipeline-default.ncl` is the repo-local positive pipeline preset; fixtures under `fixtures/pipeline-invalid-*.ncl` are negative contract examples.
- `review-product-schema.ncl` defines typed/contracted review-product artifact template generation.
- `review-product-template.ncl` is the repo-local positive review-product template preset.

Export for runtime use:

```bash
nickel export config/remora/default.ncl > /tmp/remora-config.json
remora config --input /tmp/remora-config.json
```

The Rust CLI validates exported JSON again before using it. The default policy keeps provider publication disabled with `publication.provider = null` and `publication.forgejo = null` and `publication.github = null`; enabling Forgejo/Gitea or GitHub publication requires explicit provider configuration and a token environment variable name. Scheduled review iteration is disabled by default with `schedule.enabled = false`; enabling it requires explicit repositories, change-request ids, run limits, and retention policy.

For radar/external-analysis pipeline fixtures, use Nickel only to author the repeated path/policy wiring and then hand the exported JSON back to Rust lint in dependency order:

```bash
scripts/check-nickel-pipeline-configs.sh
```

For review-product surfaces, use Nickel to author the operator-facing artifact template/contract and keep Rust as the artifact writer/validator:

```bash
scripts/check-review-product-template.sh
```

The review-product check typechecks `config/remora/review-product-template.ncl`, exports a `remora.review-product-template.v1` manifest, runs `remora review-product-report --state-dir`, and verifies the Nickel artifact paths match the bounded JSON files written by Rust. The Nickel manifest is also the only external review-product/dashboard contract authority: it declares `contract_authority.mode = "nickel-only"`, forbids parallel JSON Schema contract exports, and declares the dashboard-facing `remora.review-product-summary.v1` health receipt contract while Rust still writes and validates the concrete summary output. `remora review-product-template` emits a small JSON discovery receipt with the Nickel template path, schema version, template id, artifact count, and export command for dashboards that do not already have a review orchestration report.

The script typechecks `config/remora/pipeline-default.ncl`, exports a manifest plus extraction-radar, Tiger Style radar, external-analysis, and radar-correlate configs, runs `remora pipeline contracts` to expose the Nickel manifest/export command for dashboards, runs `remora pipeline run --manifest` to lint each stage before execution and write a bounded run receipt plus optional JUnit XML export, runs `remora pipeline summarize --input` to write a compact text summary from the authoritative JSON receipt, runs `remora pipeline sarif --input` to write a read-only SARIF 2.1.0 diagnostic adapter artifact, reruns `remora pipeline run --resume` to verify completed stages with validated fresh report artifacts are recorded as skipped rather than re-executed, runs `remora pipeline lint --manifest` for the aggregate post-run manifest report, and checks that negative Nickel fixtures fail before export. The exported pipeline manifest also declares `contract_authority.mode = "nickel-only"` and forbids parallel JSON Schema contract exports for pipeline/dashboard-facing contracts; the flake check is `.#checks.x86_64-linux.nickel-pipeline-configs`. This catches config-shape drift early, but it is not a trust boundary: Rust `pipeline contracts`, `config lint`, `pipeline run`, `pipeline summarize`, `pipeline sarif`, `pipeline lint`, and runtime DTO validation still fail closed after Nickel export. `.#checks.x86_64-linux.dashboard-contract-chain` dogfoods a token-free dashboard chain by joining review-product and pipeline Nickel contract evidence.

For reasoning cron runs, use `remora orchestrate --plan-input <plan-input.json>
--config <exported-config.json> --state-dir <per-run-dir> --root <repo>
--dry-run` to persist `plan.json`, `apply-report.json`, optional
`hermes-requests.json`, and `orchestration-report.json`. Add
`--reasoning-dry-run` to also persist `hermes-report.json` after validating
extracted requests without launching a reasoning CLI, or `--reasoning-execute` to
run the selected bounded reasoning CLI client. Exported default config now uses
`reasoning.cli = "clankers"` and `reasoning.binary = "clankers"`. Per-run `--cli` and
`--binary` flags remain explicit overrides, but `clankers` is the only supported
reasoning CLI profile.
Add `--scan-root`, `--execute`,
`--isolated-worktree`, `--push-remote`, and `--publish-dry-run` only when the
same guarded execution and publication rules below are satisfied.

Use `remora reasoning --request <reasoning-request.json> --config
<exported-config.json> --dry-run` to validate saved `AskHermes` reasoning requests
against exported bounds before invoking any reasoning CLI. The command is the
bounded reasoning shell and defaults to Clankers in normal builds; the legacy
`remora hermes` alias is compatibility-only. Use `--execute` only for
explicit model runs; the shell expands the configured Clankers command template
(`reasoning.cli = "clankers"`) and rejects malformed or mismatched
JSON responses before accepting output. Per-run `--cli`, `--binary`, `--model`,
`--provider`, `--toolsets`, and cap flags override exported reasoning defaults.

Use `remora review-fetch --config <exported-config.json> --change-request <id>
--output <review-input.json>` to fetch bounded Forgejo/Gitea or GitHub review metadata and
diff observations into neutral `CodeReviewInput`; it validates config and bounds
before token resolution. Use `remora review --input <review-input.json>
--config <exported-config.json> --dry-run` to plan review-side shell runs from
bounded neutral change-request observations. `--reasoning-dry-run` validates extracted review `AskHermes` requests,
`--reasoning-execute` runs the selected bounded reasoning CLI client, and `--publish-dry-run`
validates neutral review comment/summary effects without provider calls or token
resolution. `remora review-orchestrate --config <exported-config.json>
--state-dir <dir> (--input <review-input.json> | --change-request <id>)` writes
fixed scheduler artifacts for review input, Hermes requests, review report,
optional Hermes/publication reports, and the top-level orchestration report.
Use `remora review-schedule --config <exported-config.json> --state-dir <dir>
--dry-run` to iterate the explicit configured schedule queue without provider
calls. Repository entries may also set `discover_open_change_requests = true`, a
positive `discovery_limit`, and optionally `discovery_base_branch`; discovery is
only performed by `--execute`, fetches one bounded open-CR/PR page for that base,
and deduplicates discovered ids with explicit `change_requests`. Repository
entries may set `reasoning = null` to inherit the top-level defaults or provide a
complete `reasoning` object, for example `cli = "clankers"` and
`binary = "./clankers"`, when one repository needs a different reasoning client.
Use `--execute`
only after dry-run review; it acquires `review-schedule.lock`, processes bounded
child `runs/` directories, writes `review-schedule-report.json`, and applies
configured retention.
`--publish-execute` requires enabled Forgejo/Gitea or GitHub publication config,
checks repository identity and supported effects before token resolution, then
publishes neutral review comments and summaries as bounded authenticated
issue-thread comments. Inline provider review threads are deferred until the
neutral input contains provider-specific commit/position metadata.

When enabling Forgejo/Gitea or GitHub publication, set only the environment variable name
in Nickel, for example `token_env = "REMORA_FORGE_TOKEN"`. Keep the token
value in the runtime environment and out of Nickel, exported JSON, execution
reports, logs, and docs. Run `remora apply --dry-run` first, then use guarded
`apply --execute --isolated-worktree <path> --push-remote <configured-remote>`
when provider publication needs the prepared branch to exist remotely;
Remora does not infer remotes. Run `remora publish --dry-run` against that
saved report before `remora publish --execute`. Prepared ChangeRequests
should be published only from reports that include successful check, commit,
bounded changed-file, and provider pushed-ref evidence.
