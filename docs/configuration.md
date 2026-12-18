# Remora Configuration

Remora keeps core invariants in Rust and uses Nickel only for external operator policy.

## Nickel source of truth

The repo-local default policy is:

```text
config/remora/default.ncl
```

The repo-local radar pipeline generator is:

```text
config/remora/pipeline-default.ncl
```

It imports `config/remora/pipeline-schema.ncl`, whose Nickel annotations and contracts constrain relative roots/state paths, artifact roles, policy profiles, external source kinds, SHA256 digest shape, and numeric bounds before JSON export. Exported stage configs still go through Rust validation; Nickel is a config authoring aid, not the artifact/provenance trust boundary.

It is checked by:

```bash
nickel typecheck config/remora/default.ncl
nickel export config/remora/default.ncl > /tmp/remora-config.json
scripts/check-nickel-pipeline-configs.sh
```

Then validate the exported runtime JSON with the Rust CLI:

```bash
remora config --input /tmp/remora-config.json
```

A planning run can consume the same exported config:

```bash
remora plan --input plan-input.json --config /tmp/remora-config.json
```

Cron or other schedulers can use the same config with persisted per-run artifacts:

```bash
remora orchestrate \
  --plan-input plan-input.json \
  --config /tmp/remora-config.json \
  --state-dir /tmp/remora-runs/<run-id> \
  --root <repo> \
  --dry-run
```

`orchestrate` writes fixed JSON filenames under the explicit state directory
and does not infer output locations, remotes, providers, tokens, or publication
policy from the ambient environment. When a generated plan contains `AskHermes`
effects, orchestration also writes `hermes-requests.json`; with
`--reasoning-dry-run` or `--reasoning-execute`, it writes `hermes-report.json` with
validated request/report status.

The same exported config can supply bounds for executing a saved Hermes request:

```bash
remora reasoning \
  --request /tmp/remora-hermes-request.json \
  --config /tmp/remora-config.json \
  --dry-run
```

`remora reasoning --execute` invokes the configured bounded reasoning CLI command
template and accepts only typed JSON validated by Rust against the request
purpose. Exported config may set `reasoning.cli`, `reasoning.binary`, optional
`reasoning.model`, `reasoning.provider`, `reasoning.toolsets`, and per-client
stdout/stderr/timeout caps; command-line flags override those defaults only for
the current run. Use `reasoning.cli = "clankers"` and
`reasoning.binary = "./clankers"` to dogfood Clankers from cron config without
extra flags. The deterministic core still only sees validated `AskHermes`
request/response data.

Review-side shell runs use the same exported bounds without adding Nickel-only
invariants:

```bash
remora review \
  --input review-input.json \
  --config /tmp/remora-config.json \
  --dry-run
```

`remora review-fetch` consumes the same explicit Forgejo/Gitea or GitHub config and a
`--change-request <id>` to produce bounded neutral `CodeReviewInput` JSON. It
validates config, bounds, and request parameters before token resolution, fetches
change-request metadata, raw diff data, GitHub pull-request head check-run
summaries, and Forgejo/Gitea pull-request head commit statuses, then maps them
into neutral `CodeReviewInput` JSON, returns a review plan
and extracted Hermes requests, and requires an explicit mode for side effects.
`--reasoning-dry-run` validates planned review model requests without launching a
reasoning CLI, `--reasoning-execute` runs the selected bounded reasoning CLI client, and
`--publish-dry-run` validates neutral review publication effects without
resolving credentials or calling forge APIs. `review-orchestrate` persists a
cron-friendly review run under `--state-dir`, either from `--input <json>` or by
fetching `--change-request <id>`, and writes fixed review input, Hermes request,
review report, optional Hermes report, optional publication report, and top-level
orchestration artifacts. `--publish-execute` requires an
explicit exported config with enabled Forgejo/Gitea or GitHub publication, validates the
review repository and effect support before resolving the token, then maps neutral
review feedback to bounded authenticated issue-comment requests. Inline provider
review threads remain a future change requiring explicit provider commit/position
metadata.

## Boundary rule

For radar/external-analysis demos, `scripts/check-nickel-pipeline-configs.sh` exports `pipeline-default.ncl` into a manifest plus stage configs, runs `remora pipeline run --manifest` so Rust lints each stage immediately before execution and emits a bounded run receipt plus optional JUnit XML export, runs `remora pipeline summarize --input` to derive compact operator text from that authoritative JSON receipt without re-running stages, runs `remora pipeline sarif --input` to derive a bounded SARIF 2.1.0 diagnostic artifact from the same JSON receipt without parsing JUnit or text, reruns `remora pipeline run --resume` so existing deterministic report artifacts are skipped only after report-shape and config-freshness validation, with structured `skipped_stage_count` evidence, then runs `remora pipeline lint --manifest` to produce a single aggregate post-run report, and confirms negative Nickel fixtures fail for absolute paths, empty ids, stale Tiger Style policy keys, unsupported external sources, bad digests, and invalid bounds. The exported pipeline manifest declares Nickel-only contract authority for pipeline/dashboard-facing contracts and forbids parallel JSON Schema contract exports.

Nickel is for typed, mergeable project/operator policy: bounds presets, update grouping, forge capabilities, provider publication enablement, reasoning CLI defaults, review tone, and verification gates. The exported JSON is still validated by Rust before use.

Provider publication defaults to disabled. To publish to Forgejo/Gitea, an exported policy must explicitly set `publication.enabled = true`, choose `provider = "Forgejo"` or `"Gitea"`, and provide the `publication.forgejo` API base URL, repository identity, branches, token environment variable name, and response byte bound. To publish to GitHub, choose `provider = "GitHub"` and provide the same explicit fields under `publication.github` (for example `api_base_url = "https://api.github.com"`). Disabled publication must leave provider configuration null so Remora does not infer ambient forge defaults.

Scheduled review iteration is also explicit Nickel policy. Leave `schedule.enabled = false` for no cron queue. To enable it, set `schedule.enabled = true`, a positive `max_runs_per_invocation`, `retention_run_count`, and bounded `repositories` entries with exactly one provider config plus explicit `change_requests` or explicit discovery fields. Discovery is disabled by default; setting `discover_open_change_requests = true` requires a positive `discovery_limit` and optionally `discovery_base_branch`, and `review-schedule --execute` fetches only one bounded page of open CRs/PRs for that branch before deduplicating with explicit ids. A repository may set `reasoning = null` to inherit top-level reasoning defaults or provide a complete `reasoning` object to override the CLI profile, binary, model/provider/toolsets, and caps for that repository's scheduled items only. `remora review-schedule --dry-run` validates and writes schedule artifacts without provider calls, including when discovery is enabled; `--execute` fetches each configured or discovered change request and records per-item success/failure under `runs/`.

Example Forgejo/Gitea publication block:

```nickel
publication = {
  enabled = true,
  provider = "Forgejo",
  forgejo = {
    api_base_url = "https://forge.example",
    owner = "example-owner",
    repository = "example-repo",
    base_branch = "main",
    head_branch = "remora/update-example",
    token_env = "REMORA_FORGE_TOKEN",
    max_response_bytes = 16384,
  },
}
```

Only the environment variable name belongs in Nickel. The token value must live
in the process environment at runtime and must not be written to config JSON,
plans, execution reports, docs, or logs.

Operators should run `apply --dry-run` before any guarded `apply --execute`, save
the apply JSON output, pass `--push-remote <configured-remote-name>` when
provider publication needs a remote head branch, run `publish --dry-run
--execution-report <apply-output> --config <config>` to revalidate publication
evidence without resolving tokens, and only then run `publish --execute` from
the same report. Publication is allowed only from execution reports that contain
successful check evidence, prepared commit evidence, bounded changed-file
evidence, and pushed-ref evidence for provider publication. The configured
`head_branch` must match the prepared draft branch and pushed ref.

Nickel must not replace `remora-core` validation for Hermes responses, planning invariants, capability checks, or bounded fail-closed behavior.
