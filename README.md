# changebot

Forge-agnostic dependency update and code review automation powered by a Rust
functional core and Hermes-assisted shell orchestration.

## Operator policy

Hermes cron and other schedulers should load the repo-local operator policy in
[`docs/operator-policy.md`](docs/operator-policy.md) before running changebot. The
policy defines update grouping, review tone, verification expectations, and
escalation rules.

Typed runtime policy lives in Nickel under [`config/changebot/`](config/changebot/).
Export it to JSON before invoking the CLI:

```bash
nickel export config/changebot/default.ncl > /tmp/changebot-config.json
changebot config --input /tmp/changebot-config.json
changebot plan --input plan-input.json --config /tmp/changebot-config.json
```

See [`docs/configuration.md`](docs/configuration.md) for the boundary between
Nickel policy and Rust core validation. Repeated radar/external-analysis fixture
wiring can also be generated from typed Nickel and dogfooded through Rust lint:

```bash
scripts/check-nickel-pipeline-configs.sh
# Or, after exporting config/changebot/pipeline-default.ncl manifest/configs:
changebot pipeline run --manifest /tmp/changebot-pipeline-demo/configs/pipeline-manifest.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-run-report.json \
  --junit-output /tmp/changebot-pipeline-demo/configs/pipeline-run-report.xml
changebot pipeline summarize --input /tmp/changebot-pipeline-demo/configs/pipeline-run-report.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-run-summary.txt
changebot pipeline sarif --input /tmp/changebot-pipeline-demo/configs/pipeline-run-report.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-run-report.sarif
changebot pipeline run --resume --manifest /tmp/changebot-pipeline-demo/configs/pipeline-manifest.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-run-resume-report.json
changebot pipeline lint --manifest /tmp/changebot-pipeline-demo/configs/pipeline-manifest.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-lint-report.json
```

Hermes cron can use `changebot orchestrate` to persist scheduler-friendly stage
artifacts without shell path plumbing:

```bash
changebot orchestrate \
  --plan-input plan-input.json \
  --config /tmp/changebot-config.json \
  --state-dir /tmp/changebot-runs/$(date -u +%Y%m%dT%H%M%SZ) \
  --root <repo> \
  --dry-run
```

The command writes fixed JSON artifact names in the explicit state directory:
`plan.json`, `apply-report.json`, optional `scan-report.json`, optional
`hermes-requests.json`, optional `hermes-report.json`, optional
`publish-report.json`, and `orchestration-report.json`. A guarded disposable
forge dogfood lane can consume an executed apply report and provider publication
config, require disposable-target markers plus an allowlisted API base URL, and
write per-stage readiness receipts before a dry-run or explicitly allowed live
publication attempt; see
[`docs/examples/disposable-forge-dogfood-lane.md`](docs/examples/disposable-forge-dogfood-lane.md)
and `scripts/check-disposable-forge-dogfood-lane.sh`. The native Aspen path also
has a token-free Patch request smoke:

```bash
changebot aspen-patch-dry-run \
  --input docs/examples/aspen-patch-dry-run-input.json \
  --output-dir /tmp/changebot-aspen-patch-dry-run
```

It records `aspen-patch-request.json` and `aspen-patch-result.json` through the
bounded recording publisher seam. The guarded execute path can call Aspen's
native Patch COB CLI through `scripts/aspen-cli-patch-publisher.py`:

```bash
changebot aspen-patch-execute \
  --input docs/examples/aspen-patch-dry-run-input.json \
  --publisher-command scripts/aspen-cli-patch-publisher.py \
  --output-dir /tmp/changebot-aspen-patch-execute
```

See [`docs/examples/aspen-patch-dry-run.md`](docs/examples/aspen-patch-dry-run.md),
[`docs/examples/aspen-patch-execute.md`](docs/examples/aspen-patch-execute.md),
`scripts/check-aspen-patch-dry-run.sh`, and
`scripts/check-aspen-cli-patch-publisher.sh`. Add `--hermes-dry-run`
to validate extracted `AskHermes` requests during orchestration without invoking
a reasoning CLI, or `--hermes-execute` to run the bounded reasoning CLI client
and persist validated typed responses before apply/publish artifacts. The
reasoning shell is selected with explicit command templates: exported operator
config supplies the default `reasoning.cli` / `reasoning.binary`, while command-line
`--cli` and `--binary` flags override it for one run. The default profile is `clankers` when built with default features. Build with the
`hermes` Cargo feature and set `--cli hermes --binary hermes` only for Hermes-backed
runs. Clankers uses its stdin command template without changing core planning
semantics.

Saved `AskHermes` reasoning effects can also be validated or executed through the
concrete reasoning CLI shell client. The legacy top-level command is still named
`hermes`, but it dispatches through the configured `reasoning.cli` template and
defaults to Clankers in normal builds:

```bash
changebot hermes \
  --request /tmp/changebot-reasoning-request.json \
  --config /tmp/changebot-config.json \
  --dry-run

changebot hermes \
  --request /tmp/changebot-reasoning-request.json \
  --config /tmp/changebot-config.json \
  --execute

changebot hermes \
  --request /tmp/changebot-reasoning-request.json \
  --config /tmp/changebot-config.json \
  --execute \
  --cli clankers \
  --binary ./clankers
```

`--dry-run` validates the request and bounds without launching a reasoning CLI.
`--execute` invokes the selected command template and accepts only typed JSON that
matches the request purpose and Changebot's Rust validators. The command-template
seam keeps Hermes and Clankers-specific flag shapes outside the validated core;
Clankers is the default profile and Hermes is opt-in via feature/config.

Extraction-radar runs turn explicit clone-scanner output into bounded, ranked,
report-only extraction candidates across repositories:

```bash
cat > /tmp/extraction-radar-config.json <<'JSON'
{
  "scanner_output_path": "/tmp/scanner-output.json",
  "bounds": null,
  "reasoning_bounds": null
}
JSON

changebot extraction-radar \
  --config /tmp/extraction-radar-config.json \
  --state-dir /var/lib/changebot/extraction-radar/project-set \
  --hermes-dry-run
```

The scanner output must be an already-captured, bounded JSON artifact from an
explicitly configured scanner. The shell adapter accepts Changebot's normalized
`changebot.extraction-scanner.v1` fixture shape or a `jscpd`-style JSON report,
then lowers clusters into core-owned extraction candidates. Changebot writes only
fixed artifacts under the explicit state directory:
`extraction-radar-input.json`, `extraction-candidates.json`,
`extraction-report.json`, `extraction-dashboard.json`,
`extraction-reasoning-requests.json`, and, when `--hermes-dry-run` or
`--hermes-execute` is present, `extraction-reasoning-report.json`.
Extraction radar never rewrites scanned repositories, creates branches, publishes
forge comments, copies unbounded snippets, or stores provider credentials. Ideas
from `../vericoder-mvp` are also ingestible as bounded external-analysis
artifacts when a separate tool has already captured `changebot.external-analysis.v1`
JSON; for raw captured Vericoder trajectory records, `changebot external-analysis
wrap-vericoder --trajectory <record.json> --trajectory-digest sha256:<digest>
--repository-id <id> --output <artifact.json>` writes that normalized wrapper
without invoking Vericoder. The `external-analysis` command reads normalized files
from explicit paths and writes only `external-analysis-input.json` /
`external-analysis-report.json` under `--state-dir`. It reports accepted,
rejected, truncated, unsupported, observation, diagnostic, and source-artifact
counts, fails closed on unsupported schemas/tool kinds/mutation claims/unbounded
snippets, and never invokes
Vericoder or depends on Vericoder runtime crates. Optional adapter registry
metadata in the external-analysis config is also report-only: see
[`docs/examples/external-analysis-adapters.md`](docs/examples/external-analysis-adapters.md)
and [`docs/examples/external-analysis-adapters.json`](docs/examples/external-analysis-adapters.json)
for multi-adapter Vericoder/Tiger Style examples, accepted read-only capability
enums, and authority-bearing capability rejection behavior.

Tiger Style quality radar runs turn `cargo tigerstyle check --output-format json`
(or fixture-compatible NDJSON) into bounded, report-only policy dashboards. Generate a
valid conservative config instead of hand-authoring policy enum casing:
```bash
changebot tigerstyle-radar sample \
  --repository-root /path/to/repo \
  --profile BoundaryFirst \
  --max-error-findings 1 \
  --max-warning-findings 3 \
  --fail-on-tool-failure \
  --output /tmp/tigerstyle-radar-config.json

changebot tigerstyle-radar \
  --config /tmp/tigerstyle-radar-config.json \
  --state-dir /var/lib/changebot/tigerstyle-radar/project \
  --hermes-dry-run
```

The generated config is equivalent to:
```json
{
  "repository_root": "/path/to/repo",
  "fixture_path": null,
  "command_args": ["cargo", "tigerstyle", "check", "--output-format", "json"],
  "tool_version": null,
  "policy": {
    "profile": "BoundaryFirst",
    "max_error_findings": 1,
    "max_warning_findings": 3,
    "fail_on_tool_failure": true
  },
  "bounds": { "max_findings": 256, "max_aggregates": 64, "max_path_bytes": 256, "max_text_bytes": 256, "max_command_args": 32, "max_stdout_bytes": 65536, "max_stderr_bytes": 16384 },
  "reasoning_bounds": { "max_repositories": 16, "max_manifests": 64, "max_candidates": 128, "max_update_batch_size": 4, "max_retry_attempts": 2, "max_repair_attempts": 1, "max_release_note_context_bytes": 65536, "max_generated_diff_bytes": 524288, "max_review_files": 64, "max_review_hunks": 256, "max_review_lines": 4096, "max_review_comments": 32, "max_ci_log_context_bytes": 65536, "max_queued_change_requests": 16 }
}
```

Use `fixture_path` for saved NDJSON from `../tigerstyle/` experiments or tests;
otherwise `command_args` runs from `repository_root`. Supported rollout profile
JSON values are `Smoke`, `BoundaryFirst`, `InventoryOnly`, and `HardGate`; alert status
comes only from explicit threshold policy, not ambient tool defaults. The command
writes fixed artifacts under `--state-dir`: `tigerstyle-radar-input.json`,
`tigerstyle-findings.json`, `tigerstyle-report.json`,
`tigerstyle-dashboard.json`, `tigerstyle-reasoning-requests.json`, and optional
`tigerstyle-reasoning-report.json` when `--hermes-dry-run` or `--hermes-execute`
is selected. The dashboard is intended for cron/operator routing and includes
bounded counts by severity, lint, group, crate, file, fixability, rollout
profile, runner status, and truncation state without raw stdout/stderr,
provider payloads, environment variables, credentials, or unbounded snippets.
Tiger Style radar is no-mutation: it does not apply fixes, edit source files,
create suppressions, publish forge comments, or write outside the explicit state
directory. Treat `../tigerstyle/` as a tool/reference checkout; Changebot core
owns normalized deterministic models and does not depend on Tiger Style crates.

Radar correlation runs after extraction radar and Tiger Style radar when operators
want the extraction queue prioritized by repeated quality-policy evidence:

```bash
changebot radar-correlate sample \
  --extraction-candidates /var/lib/changebot/extraction-radar/project-set/extraction-candidates.json \
  --tigerstyle-repository-id repo-a \
  --tigerstyle-findings /var/lib/changebot/tigerstyle-radar/repo-a/tigerstyle-findings.json \
  --external-analysis /var/lib/changebot/external/vericoder-trajectory/external-analysis-report.json \
  --output /tmp/radar-correlation-config.json

changebot radar-correlate \
  --config /tmp/radar-correlation-config.json \
  --state-dir /var/lib/changebot/radar-correlation/project-set \
  --hermes-dry-run
```

The sample command emits a conservative config from explicit paths only; it does
not read artifacts, infer repositories, invoke tools, mutate source files, or
require credentials. Existing configs can be preflighted without running the
pipeline:

```bash
changebot config lint --kind extraction-radar --input /tmp/extraction-radar-config.json
changebot config lint --kind tigerstyle-radar --input /tmp/tigerstyle-radar-config.json
changebot config lint --kind external-analysis --input /tmp/external-analysis-config.json
changebot config lint --kind radar-correlate --input /tmp/radar-correlation-config.json
changebot config lint --kind forge-provider --input docs/examples/native-forge-http-provider.json
changebot config lint --kind forge-provider --input docs/examples/native-forge-aspen-provider.json
changebot config lint --kind forge-provider --input docs/examples/native-forge-git-only-provider.json
changebot pipeline run --manifest /tmp/changebot-pipeline-demo/configs/pipeline-manifest.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-run-report.json \
  --junit-output /tmp/changebot-pipeline-demo/configs/pipeline-run-report.xml
changebot pipeline summarize --input /tmp/changebot-pipeline-demo/configs/pipeline-run-report.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-run-summary.txt
changebot pipeline sarif --input /tmp/changebot-pipeline-demo/configs/pipeline-run-report.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-run-report.sarif
changebot pipeline run --resume --manifest /tmp/changebot-pipeline-demo/configs/pipeline-manifest.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-run-resume-report.json
changebot pipeline lint --manifest /tmp/changebot-pipeline-demo/configs/pipeline-manifest.json \
  --output /tmp/changebot-pipeline-demo/configs/pipeline-lint-report.json
```

`config lint` deserializes the selected config kind through Changebot's typed Rust
validators and bounds checks, then reads only the explicit artifact paths named
by that config to catch missing files and artifact-kind/schema mismatches before
a pipeline run. The `forge-provider` lint kind validates native provider
descriptors without credentials: HTTP API forges stay HTTP-native and reject
Aspen object mapping requirements, Aspen descriptors advertise the Aspen provider
family plus mapping requirement, and Git-only descriptors keep publication
capabilities disabled while allowing patch-series artifacts. See
[`docs/examples/native-forge-providers.md`](docs/examples/native-forge-providers.md)
for token-free HTTP, Aspen, and Git-only descriptors. For example, radar correlation lint requires extraction
candidates to be `changebot.extraction-candidates.v1`, Tiger Style findings to
be `changebot.tigerstyle-findings.v1`, and external-analysis handoffs to be
either validated `changebot.external-analysis.v1` artifacts or valid
`external-analysis-report.json` summaries whose listed artifacts also validate.
It returns a bounded JSON `status=ok` report on success. When `--output <path>`
is provided, lint persists the same report for success or a `status=error`
report before returning nonzero on failure. Error reports include stable
structured diagnostics with `code`, `field`, `artifact_role`, optional `path`,
`severity`, and `message` fields so operators can route issues such as
`artifact_kind_mismatch`, `artifact_path_unavailable`, and `stale_policy_field`
without parsing prose. `pipeline sarif --input <report.json>` converts supported `config lint`, `pipeline lint`, and `pipeline run` JSON receipts into bounded SARIF 2.1.0 for code-quality uploaders; it is read-only, does not parse JUnit or text summaries, and does not re-run stages or lint. `pipeline lint` composes these same validators over a Nickel-exported manifest: it reads only the manifest's explicit `config_exports` and `lint_order`, runs the per-kind checks in dependency order, emits one aggregate `pipeline lint` report, and rejects manifest drift such as unsupported schema versions, duplicate/unknown kinds, or order/export mismatches without inferring replacement paths. `pipeline run` uses the same manifest, lints each stage immediately before execution or resume skip, runs extraction/Tiger Style/radar correlation with Hermes dry-run semantics, runs external-analysis import read-only, writes per-stage artifacts under the manifest `state_dir`, and emits a bounded receipt with the embedded lint report plus stage report paths. When `--junit-output <report.xml>` is present, it also writes a derived CI-friendly JUnit XML testsuite with one testcase per stage; JSON stdout or `--output` remains the authoritative structured receipt. `pipeline summarize --input <pipeline-run-report.json>` reads that authoritative receipt without re-running stages and emits compact text by default or a bounded JSON summary with `--format json`; it returns nonzero after writing the summary when the run status is not `ok`. With explicit `--resume`, already completed stages whose deterministic report artifact exists, parses with the expected report shape, and is not older than that stage config are recorded as `status=skipped` and counted in `skipped_stage_count`; without `--resume`, existing artifacts do not change normal execution semantics. Lint still fails closed on stale fields such as Tiger
Style `fail_on_error_count` / `fail_on_warning_count` before running scanners,
tools, reasoning backends, or radar correlation. For fully custom policies, the
same config shape can be written by hand:

```json
{
  "extraction_candidates_path": "/var/lib/changebot/extraction-radar/project-set/extraction-candidates.json",
  "tigerstyle_findings": [
    {
      "repository_id": "repo-a",
      "path": "/var/lib/changebot/tigerstyle-radar/repo-a/tigerstyle-findings.json"
    }
  ],
  "external_analysis": [
    {
      "path": "/var/lib/changebot/external/vericoder-trajectory/external-analysis-report.json"
    }
  ],
  "external_analysis_bounds": null,
  "policy": {
    "severity_error_weight": 900,
    "severity_warning_weight": 300,
    "repeated_lint_weight": 200,
    "repeated_group_weight": 120,
    "cross_repository_weight": 250,
    "high_priority_threshold": 2000
  },
  "bounds": null,
  "reasoning_bounds": null,
  "max_artifact_bytes": 1048576,
  "max_dashboard_candidate_ids": 16
}
```

`radar-correlate` reads existing source artifacts only: extraction candidates
from `extraction-candidates.json`, Tiger Style findings from one or more
`tigerstyle-findings.json` files, and optional bounded
`changebot.external-analysis.v1` artifacts from tools such as Vericoder, or the
`external-analysis-report.json` summary emitted by `changebot external-analysis`;
when a summary is supplied, `radar-correlate` resolves and validates the bounded
normalized artifact paths listed inside it. It does not re-run clone scanners,
run Tiger Style, invoke Vericoder, inspect raw source trees, rewrite files,
publish forge comments, or mutate source radar artifacts.
The deterministic report ranks extraction candidates by clone evidence plus
overlapping Tiger Style findings, with policy weights for
error severity, warning severity, repeated lint IDs, repeated groups, and
cross-repository evidence; `high_priority_threshold` controls dashboard high-
priority counts. Fixed artifacts are written only under `--state-dir`:
`radar-correlation-input.json`, `radar-correlation-overlaps.json`,
`radar-correlation-report.json`, `radar-correlation-dashboard.json`,
`radar-correlation-reasoning-requests.json`, and optional
`radar-correlation-reasoning-report.json` when `--hermes-dry-run` or
`--hermes-execute` is selected. The dashboard is intended for cron routing and
summarizes accepted source artifacts, extraction candidates, Tiger Style findings,
overlaps, correlated candidates, unmatched findings, diagnostics by reason code,
top candidate IDs, high-priority counts, and report-only external-analysis
summary fields (`external_observation_count`, `external_correlation_count`,
`external_correlated_candidate_count`, `external_top_candidate_ids`,
`external_counts_by_tool_kind`, and `external_counts_by_match_reason`) without
raw scanner payloads, stdout/stderr, credentials, environment variables, or
unbounded source snippets. `radar-correlation-report.json` includes bounded
report-only external
correlations by normalized repository/file span, selected-text digest, and source
artifact IDs; those imported observations do not create branches/comments,
mutate repositories, or override gate status. For captured external-tool dogfood,
keep the raw tool output as a source artifact and wrap it in
`changebot.external-analysis.v1` before import. For captured Vericoder trajectory
records, prefer the bounded helper instead of hand-writing wrapper JSON:

```bash
sha256sum /path/to/vericoder/record.json
changebot external-analysis wrap-vericoder \
  --trajectory /path/to/vericoder/record.json \
  --trajectory-digest sha256:<digest> \
  --repository-id repo-a \
  --selected-text-digest sha256:<radar-selected-text-digest> \
  --output /var/lib/changebot/external/vericoder-trajectory/changebot-external-analysis.json
```

The helper validates `vericoder.trajectory-record.v1`, writes a validated
`changebot.external-analysis.v1` artifact, and still does not invoke Vericoder or
inspect ambient repository state. For a self-contained fixture that dogfoods this
handoff end to end, generate or run the radar demo with the Vericoder-wrapper
external source:

```bash
changebot radar-demo --output-dir /tmp/changebot-radar-demo --external-source vericoder-wrapper
changebot radar-demo --output-dir /tmp/changebot-radar-demo-run --external-source vericoder-wrapper --run
# Equivalent alias:
changebot pipeline sample --output-dir /tmp/changebot-pipeline-demo --external-source vericoder-wrapper --run
```

That demo writes a raw `fixtures/vericoder-trajectory-record.json`, runs
`external-analysis wrap-vericoder` before import when `--run` is supplied, and
then correlates the wrapped artifact report-only with extraction/Tiger Style
radar outputs. It still does not spawn Vericoder, inspect ambient repositories,
mutate files, publish comments, create branches, or mark gates passed. Lint the resulting external-analysis config
with `changebot config lint --kind external-analysis`, import it with
`changebot external-analysis`, and check `radar-correlation-report.json` via
`input.external_correlation_count` and `external_correlations[].match_reasons`.
This verifies the adapter boundary without granting the external tool mutation,
comment, branch, or gate authority. Advisory reasoning classifies top correlated
candidates only after deterministic ranking; provider failures preserve
deterministic artifacts and never change the ranked report.

Code-review runs can be fetched from Forgejo/Gitea or GitHub and then planned from the
resulting bounded `CodeReviewInput` JSON file:

```bash
changebot review-fetch \
  --config changebot-config.json \
  --change-request 7 \
  --output review-input.json

changebot review-orchestrate \
  --config changebot-config.json \
  --state-dir /var/lib/changebot/reviews/project-7 \
  --change-request 7 \
  --hermes-dry-run \
  --publish-dry-run

changebot review \
  --input review-input.json \
  --dry-run

changebot review \
  --input review-input.json \
  --hermes-dry-run

changebot review \
  --input review-input.json \
  --publish-dry-run

changebot review \
  --input review-input.json \
  --config changebot-config.json \
  --publish-execute
```

`--dry-run` emits the pure review plan and extracted Hermes requests without
side effects. `--hermes-dry-run` validates review `AskHermes` requests without
launching a reasoning CLI; `--hermes-execute` runs the bounded reasoning CLI
client selected by `--cli hermes|clankers` and `--binary <path>`.
`--publish-dry-run` validates neutral review comment/summary/patch effects
through the in-memory forge contract and does not resolve tokens or call forge
providers. `review-fetch` is shell-only, requires explicit enabled Forgejo/Gitea or GitHub
config, validates the change-request id and bounds before token resolution, then
fetches change-request metadata, raw diff data, and bounded provider CI/status
summaries for GitHub and Forgejo/Gitea through bounded provider requests to
produce neutral `CodeReviewInput`. When `--output` is present, `review-fetch`
also writes a sibling `inline-anchor-coverage.json` artifact with bounded total,
left-side, right-side, and per-file anchor counts. `review-orchestrate` is the scheduler-friendly wrapper:
it writes fixed `review-input.json`, `inline-anchor-coverage.json`,
`review-hermes-requests.json`, `review-report.json`, `review-dashboard.json`,
optional `review-hermes-report.json`, optional `review-publish-report.json`,
and `review-orchestration-report.json` artifacts under an explicit
`--state-dir`. The dashboard artifact joins bounded review counts, escalation
reason-code counts, inline-anchor coverage totals, and optional publication
routing-code counts for operator dashboards. It accepts exactly one input source,
`--change-request <id>` for provider-backed fetch or `--input <json>` for a saved
review input, and keeps Hermes/publication stages behind explicit flags.
`review-schedule` is the multi-repository cron wrapper around review orchestration:
it requires explicit `schedule` entries in the exported operator config, creates a
local lockfile under `--state-dir`, processes at most
`schedule.max_runs_per_invocation` configured or explicitly discovered change
requests into `runs/<safe-repo-and-cr-id>/`, writes
`review-schedule-report.json`, `review-schedule-rollup.json`, and
`review-schedule-index.json`, and prunes old child run directories according to
`schedule.retention_run_count`. `review-schedule summarize --state-dir <dir>`
reads the index plus latest rollup and emits compact JSON by default, or one-line
text with `--format text`, so cron dashboards do not scan retained run
directories. `review-schedule status --state-dir <dir>` reads the same root index
and latest rollup-derived summary data, then emits compact health JSON/text
without scanning child run directories; if the normal index is unavailable, it
can surface bounded `review-schedule-pre-run-failure.json` setup failure evidence
from the state directory with `pre_run_failure_count=1`. `--fail-on failed`,
`--fail-on pre_run_failure`, or `--fail-on <failure_code>` makes summarize or status exit nonzero when selected outcomes are present,
so cron can gate on classified outcomes without custom JSON parsing. Status uses
the same selectors to report `health=alert` and to fail closed when selectors match. Each successfully constructed status invocation writes bounded `review-schedule-last-status.json` at the state root with selector names, matched selector names, health, alerting, and source artifact paths so dashboards can explain status exits without parsing stderr. `review-schedule summarize --config <operator-config.json>` uses configured `schedule.summary_fail_on` and per-repository `schedule.repositories[].summary_fail_on` defaults when explicit CLI `--fail-on` selectors are absent; explicit CLI selectors override config defaults. Schedule reports, rollups, summaries, and status artifacts include bounded
`failure_code_counts` rows for `config_error`, `lock_contention`,
`provider_failure`, `child_review_failure`, and `other`, allowing cron alerts to
route without parsing human error text. Copyable cron/systemd operator sequences and a token-free dry-run sample config
with stable artifact paths and failure behavior live in
`docs/examples/review-schedule-cron.md`,
`docs/examples/review-schedule-systemd.md`,
`docs/examples/review-schedule-dry-run-config.json`, and the Tile-specific
Clankers observer example in
`docs/examples/tile-clankers-review-schedule.md`.
Per-repository discovery is disabled by default;
when `discover_open_change_requests = true`, `--execute` fetches one bounded page
of open CRs/PRs for the configured or overridden base branch using
`discovery_limit`, then deduplicates them with any explicit `change_requests`. In
`--dry-run` mode it writes planned per-item artifacts without resolving provider
tokens or calling providers, even when discovery is enabled. Each scheduled
repository may set a complete nullable `reasoning` override; when present, that
repository's review items use the override's `cli`, `binary`, model/provider/toolsets,
and execution caps while other repositories inherit top-level `reasoning`.
`--publish-execute` requires explicit enabled provider
config, checks
that the review repository matches that config, and then publishes supported
review comments/summaries through the selected provider adapter. GitHub and
Forgejo/Gitea comments with observed neutral inline anchors publish through
provider inline review endpoints; provider diff parsing records anchors for
additions, unchanged context lines, and supported deletion-side lines with
explicit `LEFT`/old-position semantics. GitHub also maps
explicit multi-line anchor ranges through `start_line` / `start_side` when
present. Forgejo/Gitea's
verified inline contract is single-line, so ranged anchors stay on the
issue-thread fallback path rather than guessing range positions. Unanchored
comments and configurations without inline support stay on the issue-thread or
summary fallback path with a bounded escalation effect explaining that the
requested inline comment could not be anchored. Review reports expose bounded
`escalation_note_count`, `escalation_reason_code_counts`, and
`escalation_notes` summaries with reason, stable `reason_code`, finding count,
category, and neutral file/line metadata, so operators do not
need to inspect raw effects for fallback causes. Review
publication reports preserve existing comment URL lists and add bounded
`comment_details` entries with provider result id, URL, neutral channel
(`inline` or `issue-thread`), and stable `routing_reason_code` values such as
`inline_posted`, `missing_inline_anchor`, `range_unsupported`, or
`provider_inline_unavailable` so operators can see whether fallback was used.
The same reports also include bounded `routing_reason_code_counts` aggregates
for dashboard summaries.

Forgejo/Gitea and GitHub publication are opt-in. Operators must explicitly enable a
provider in Nickel, keep token values in environment variables only, run
`apply --dry-run` first, save guarded `apply --execute` output, pass
`--push-remote <remote>` when provider publication needs a remote head
branch, revalidate the saved report with `publish --dry-run`, and publish only
from guarded execution reports with commit, pushed-ref, check, and bounded
changed-file evidence. See
[`docs/operator-policy.md`](docs/operator-policy.md#forgejogitea-publication).

## Hermes plugin status

Changebot is CLI/service-first. A Hermes plugin is deferred until real operator
runs expose a concrete first-class UX or integration gap. See
[`docs/hermes-plugin-decision.md`](docs/hermes-plugin-decision.md).

## Development

```bash
nix develop
cargo test -p changebot-core
cargo test -p changebot-std
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
nix flake check
```
