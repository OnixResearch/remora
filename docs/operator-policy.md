# Changebot Operator Policy

This policy is the repo-local Hermes operating guide for running changebot from cron or another scheduler. It is intentionally forge-neutral and uses `ChangeRequest` terminology.

## Scope

Changebot automates two workflows:

1. Dependency updates: scan manifests, plan bounded updates, update branches or patch series, run checks, and prepare ChangeRequest drafts.
2. Code review: inspect ChangeRequest diffs, summarize intent and risk, produce bounded findings, suggest patches, and triage failing checks.

Hermes assists with synthesis and review reasoning only through validated shell effects. Deterministic planning remains in `changebot-core`.

## Cron entrypoints

Use the CLI first; do not require a Hermes plugin for routine operation.

```bash
changebot scan --root <repo> --max-depth 12 --max-manifests 256

changebot plan --input <plan-input.json>

changebot apply --plan <plan.json> --dry-run

changebot orchestrate \
  --plan-input <plan-input.json> \
  --config <operator-config.json> \
  --state-dir <per-run-state-dir> \
  --root <repo> \
  --dry-run

changebot hermes \
  --request <hermes-request.json> \
  --config <operator-config.json> \
  --dry-run

changebot review \
  --input <review-input.json> \
  --dry-run

changebot review \
  --input <review-input.json> \
  --hermes-dry-run

changebot review \
  --input <review-input.json> \
  --publish-dry-run

changebot extraction-radar \
  --config <extraction-radar-config.json> \
  --state-dir <per-run-state-dir> \
  --hermes-dry-run

changebot tigerstyle-radar \
  --config <tigerstyle-radar-config.json> \
  --state-dir <per-run-state-dir> \
  --hermes-dry-run

changebot radar-correlate \
  --config <radar-correlation-config.json> \
  --state-dir <per-run-state-dir>

changebot external-analysis \
  --config <external-analysis-config.json> \
  --state-dir <per-run-state-dir>

changebot external-analysis wrap-vericoder \
  --trajectory <record.json> \
  --trajectory-digest sha256:<digest> \
  --repository-id <id> \
  --output <changebot-external-analysis.json> \
  [--selected-text-digest sha256:<digest>]

changebot config lint \
  --kind <extraction-radar|tigerstyle-radar|external-analysis|radar-correlate> \
  --input <config.json>

changebot operator-stint sample \
  --owner <owner> \
  --repo-name <repo> \
  --branch <branch> \
  --head-ref <commit-or-ref> \
  --output <operator-stint.json>

changebot operator-stint \
  --input <operator-stint.json> \
  --state-dir <per-run-state-dir> \
  --dry-run

changebot review-schedule status \
  --state-dir <schedule-state-dir> \
  --operator-state-dir <per-run-state-dir> \
  --fail-on missing_receipts,unverified_delegated_work,dirty_after_mutation,budget_exceeded_mutation_attempt

changebot report --plan <plan.json>
```

Use `changebot operator-stint` at autonomous-run boundaries to persist a bounded
resume packet and receipts under an explicit state directory. The input is a
validated `OperatorStint` JSON object produced by the shell/operator wrapper; the
command writes `operator-stint.json`, `repo-resume.json`,
`verification-receipts.json`, `delegation-receipts.json`, and
`post-run-review.json`. These artifacts carry active OpenSpec queue summaries,
worktree dirty state, budget decisions, side-effect/verification/delegation
receipts, verified commit/push evidence, and exactly one post-run next step.
They must not include provider tokens, raw provider payloads, raw stdout/stderr,
environment variables, or unbounded source snippets. `--dry-run` and `--execute`
are mutually exclusive; both modes validate and write only the state-dir artifact
set, with execution reserved for future wrappers that have already materialized
the input packet.

Use `review-schedule status --operator-state-dir <dir>` to join the latest
schedule rollup with the most recent operator-stint resume packet. The JSON and
text status include active OpenSpec queue, dirty state, verification status,
commit/push status, receipt-health booleans, and one next-step recommendation.
Cron gates can route on stable selectors: `missing_receipts`,
`unverified_delegated_work`, `dirty_after_mutation`, and
`budget_exceeded_mutation_attempt`, in addition to existing schedule selectors
such as `failed`, `pre_run_failure`, and `failure_code:<code>`.

Before editing operator policy or cron wiring, dogfood the checked-in dry-run
fixture so operator-only and scheduler-backed status paths stay aligned:

```bash
cd /path/to/changebot
OUT_DIR=/tmp/changebot-operator-stint-dogfood \
  ROOT="$PWD" \
  scripts/check-operator-stint-dogfood.sh
```

The script copies
`config/changebot/dogfood-review-schedule-config.json` into the output artifact
directory, runs `operator-stint sample`, `operator-stint --dry-run`,
`review-schedule --dry-run`, and `review-schedule status`, then fails closed if
required resume, rollup, index, or last-status artifacts are missing or alerting.
The script lints the copied fixture with
`changebot config lint --kind review-schedule --profile dogfood-fixture` before
it calls the scheduler. The JSON fixture is exported from the Nickel source at
`config/changebot/dogfood-review-schedule-config.ncl`; keep the exported
`config/changebot/dogfood-review-schedule-config.json` fresh with that source.
Use `SCHEDULE_CONFIG_SOURCE=/path/to/alternate.json` only when validating an
explicit alternate fixture; the same Rust contract lint applies to overrides.
Keep the default fixture token-free and publication disabled for routine dogfood
runs.

For Hermes cron, prefer `orchestrate` when a run should persist deterministic
stage artifacts. It writes `plan.json`, `apply-report.json`, optional
`scan-report.json`, optional `hermes-requests.json`, optional
`hermes-report.json`, optional `publish-report.json`, and
`orchestration-report.json` under the explicit state directory; Changebot
intentionally does not invent output locations or infer remotes/tokens from
ambient environment state. `--hermes-dry-run` validates extracted `AskHermes`
requests without model calls. `--hermes-execute` runs the same bounded reasoning
CLI client as `changebot hermes` and persists only validated typed responses.
The exported operator config supplies the default reasoning command shape through
`reasoning.cli` and `reasoning.binary`; use `--cli`/`--binary` only for explicit
per-run overrides, for example `--cli clankers --binary ./clankers`.

Use `changebot hermes` for a saved `AskHermes` request when the operator wants
Changebot to execute the model reasoning effect through a bounded external CLI
rather than only record it as effect data. Run `--dry-run` first to validate the
serialized `HermesRequest`, context bound, response schema, and CLI bounds without
launching a process. Run `--execute` only when external reasoning execution is
explicitly allowed; the shell expands the selected command template and fails
closed unless stdout is valid typed JSON matching the request purpose and
Changebot's Rust response validators. Exported config may provide optional
`reasoning.model`, `reasoning.provider`, `reasoning.toolsets`, timeout, stdout,
and stderr caps; per-run flags override those defaults and are bounded and
validated before spawn. Reasoning CLI arguments are explicit per invocation; Changebot does not persist model
credentials or infer them from repository state.

Use `changebot extraction-radar` when an operator has already captured clone or
similar-code scanner output for an explicit repository set and wants a bounded,
report-only extraction candidate lane. The config is intentionally small:

```json
{
  "scanner_output_path": "/tmp/scanner-output.json",
  "bounds": null,
  "reasoning_bounds": null
}
```

`scanner_output_path` must point at a local JSON artifact produced by an explicit
scanner invocation such as a normalized Changebot fixture-compatible report or a
`jscpd` JSON report. Changebot does not discover repositories, run scanners,
write branches, mutate source trees, or publish forge comments from this command.
It writes fixed artifacts only under `--state-dir`: `extraction-radar-input.json`,
`extraction-candidates.json`, `extraction-report.json`,
`extraction-dashboard.json`, `extraction-reasoning-requests.json`, and optional
`extraction-reasoning-report.json` when `--hermes-dry-run` or `--hermes-execute`
is selected. Treat `../vericoder-mvp` as a reference for normalized spans,
selected-text digests, backend provenance, and no-mutation artifact validation;
Changebot core keeps owned deterministic models and must not depend on Vericoder
runtime crates without a future shared-boundary OpenSpec.

Use `changebot external-analysis` when an operator has already captured a bounded
`changebot.external-analysis.v1` artifact from a tool such as `../vericoder-mvp`.
If the operator has a raw captured Vericoder `vericoder.trajectory-record.v1`
record instead, first generate the normalized wrapper with:

```bash
sha256sum /path/to/vericoder/record.json
changebot external-analysis wrap-vericoder \
  --trajectory /path/to/vericoder/record.json \
  --trajectory-digest sha256:<digest> \
  --repository-id repo-a \
  --selected-text-digest sha256:<radar-selected-text-digest> \
  --output /var/lib/changebot/external/vericoder-trajectory/changebot-external-analysis.json
```

The helper validates the captured record, preserves it as source/evidence, and
writes a validated `changebot.external-analysis.v1` artifact. It does not discover
tools, invoke Vericoder, run scanners, inspect source trees, create branches,
publish comments, mark gates passed, or mutate repositories. Operators can
continuously dogfood this handoff with a self-contained fixture:

```bash
changebot radar-demo --output-dir /tmp/changebot-radar-demo --external-source vericoder-wrapper --run
changebot pipeline sample --output-dir /tmp/changebot-pipeline-demo --external-source vericoder-wrapper --run
```

The Vericoder-wrapper demo writes `fixtures/vericoder-trajectory-record.json`,
runs `external-analysis wrap-vericoder` before importing the normalized artifact,
and correlates the wrapped evidence report-only with extraction/Tiger Style radar
outputs. It still does not spawn Vericoder or grant mutation, publish, branch, or
gate authority. A typical import
config is:

```json
{
  "artifact_paths": [
    "/var/lib/changebot/external/vericoder-trajectory/changebot-external-analysis.json"
  ],
  "bounds": null,
  "max_artifact_bytes": 65536
}
```

Each artifact must carry explicit provenance, declared read-only capabilities,
workspace-relative source artifact refs, normalized spans or selected-text
digests, and no-mutation evidence. Invalid schema versions, unsupported tool
kinds/capabilities, absolute source artifact paths, unbounded snippets, or
missing no-mutation evidence fail closed. Successful imports write fixed,
report-only artifacts under `--state-dir`: `external-analysis-input.json` and
`external-analysis-report.json`, with accepted, rejected, truncated, unsupported,
observation, diagnostic, and source-artifact counts for operator routing.

Use `changebot tigerstyle-radar` when an operator wants a report-only Tiger Style
quality-policy lane for an explicit repository. Generate a conservative config
from explicit scheduler paths to avoid hand-authored enum/threshold drift:

```bash
changebot tigerstyle-radar sample \
  --repository-root /path/to/repo \
  --profile BoundaryFirst \
  --max-error-findings 1 \
  --max-warning-findings 3 \
  --fail-on-tool-failure \
  --output /var/lib/changebot/tigerstyle-radar/repo-a/tigerstyle-radar-config.json
```

The sample command does not read repositories or fixtures, invoke Tiger Style,
inspect credentials, infer remotes, or mutate files outside `--output`. The
resulting config can consume saved fixture-compatible NDJSON from `../tigerstyle/`
experiments via `fixture_path`, or run an installed Cargo subcommand from
`repository_root` with explicit `command_args` such as `["cargo", "tigerstyle",
"check", "--output-format", "json"]`. The config records an explicit rollout
policy:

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

Allowed profile JSON values are `Smoke`, `BoundaryFirst`, `InventoryOnly`, and
`HardGate`. Treat `Smoke` and `InventoryOnly` as discovery/reporting modes,
`BoundaryFirst` as the default hardening triage profile, and `HardGate` only as
an explicit CI/operator gate after scanner stability is proven. The alert status
in `tigerstyle-report.json` and `tigerstyle-dashboard.json` is derived from the
explicit threshold policy plus runner status; cron should route on stable counts
and alert status rather than raw scanner text. Fixed artifacts are written only
under `--state-dir`: `tigerstyle-radar-input.json`, `tigerstyle-findings.json`,
`tigerstyle-report.json`, `tigerstyle-dashboard.json`,
`tigerstyle-reasoning-requests.json`, and optional
`tigerstyle-reasoning-report.json` when reasoning is explicitly requested.
Reasoning receives bounded finding summaries only and remains advisory; it must
not receive raw source, raw stdout/stderr, environment variables, credentials, or
provider payloads. Tiger Style radar must not apply fixes, edit files, create
suppressions, publish forge comments, or write outside the state directory.

Use `changebot radar-correlate` after separate extraction-radar and Tiger Style
radar stages when operators want a quality-weighted extraction queue. The command
consumes existing radar artifacts and treats them as read-only inputs; it never
re-runs clone scanners, invokes Tiger Style, scans raw source files, mutates
source artifacts, creates branches, applies fixes, publishes forge comments, or
writes outside the explicit state directory. Generate a conservative config from
explicit artifact paths with:

```bash
changebot radar-correlate sample \
  --extraction-candidates /var/lib/changebot/extraction-radar/project-set/extraction-candidates.json \
  --tigerstyle-repository-id repo-a \
  --tigerstyle-findings /var/lib/changebot/tigerstyle-radar/repo-a/tigerstyle-findings.json \
  --external-analysis /var/lib/changebot/external/vericoder-trajectory/external-analysis-report.json \
  --output /var/lib/changebot/radar-correlation/project-set/radar-correlation-config.json
```

The sample command does not read artifacts, discover repositories, invoke tools,
mutate source files, or require credentials. Repeated demo/pipeline wiring can be
authored from typed Nickel instead of hand-edited JSON:

```bash
scripts/check-nickel-pipeline-configs.sh
```

That script typechecks `config/changebot/pipeline-default.ncl`, exports a
manifest plus the four stage configs, runs `changebot pipeline run --manifest`
to lint each stage immediately before execution and write one bounded run
receipt plus optional JUnit XML export, runs `changebot pipeline summarize --input`
to write compact operator text from the authoritative JSON receipt, runs `changebot pipeline sarif --input` to write bounded SARIF 2.1.0 from the same diagnostic receipt, reruns `changebot pipeline run --resume` to verify deterministic report
artifacts are skipped only after report-shape and config-freshness validation, with structured `skipped_stage_count` evidence, runs
`changebot pipeline lint --manifest` for one aggregate post-run
report, and asserts negative Nickel fixtures fail for stale policy keys, bad
paths, bad source kinds, bad digests, and bad bounds. Nickel catches shape/path
drift before export; operators must still keep Rust `changebot config lint`,
`changebot pipeline run`, `changebot pipeline summarize`, `changebot pipeline sarif`, aggregate `changebot pipeline lint`, and runtime
validation in the handoff because Rust remains the final authority over artifact
kinds, provenance, and execution behavior.

Operators can run or lint existing/tuned pipeline configs:

```bash
changebot pipeline run --manifest /var/lib/changebot/pipeline/project-set/pipeline-manifest.json \
  --output /var/lib/changebot/pipeline/project-set/pipeline-run-report.json \
  --junit-output /var/lib/changebot/pipeline/project-set/pipeline-run-report.xml
changebot pipeline summarize --input /var/lib/changebot/pipeline/project-set/pipeline-run-report.json \
  --output /var/lib/changebot/pipeline/project-set/pipeline-run-summary.txt
changebot pipeline sarif --input /var/lib/changebot/pipeline/project-set/pipeline-run-report.json \
  --output /var/lib/changebot/pipeline/project-set/pipeline-run-report.sarif
changebot pipeline run --resume --manifest /var/lib/changebot/pipeline/project-set/pipeline-manifest.json \
  --output /var/lib/changebot/pipeline/project-set/pipeline-run-resume-report.json
changebot pipeline lint --manifest /var/lib/changebot/pipeline/project-set/pipeline-manifest.json \
  --output /var/lib/changebot/pipeline/project-set/pipeline-lint-report.json
changebot config lint --kind extraction-radar --input /var/lib/changebot/extraction-radar/project-set/extraction-radar-config.json
changebot config lint --kind tigerstyle-radar --input /var/lib/changebot/tigerstyle-radar/repo-a/tigerstyle-radar-config.json
changebot config lint --kind external-analysis --input /var/lib/changebot/external/vericoder-trajectory/external-analysis-config.json
changebot config lint --kind radar-correlate --input /var/lib/changebot/radar-correlation/project-set/radar-correlation-config.json --output /var/lib/changebot/radar-correlation/project-set/config-lint-report.json
```

Linting is read-only: it uses the same typed Rust deserialization, bounds, and
policy validators as the runtime paths, then reads only artifact paths explicitly
named by the selected config to catch missing files and handoff-kind mismatches.
`radar-correlate` lint requires `changebot.extraction-candidates.v1` extraction
artifacts, `changebot.tigerstyle-findings.v1` Tiger Style artifacts, and either
validated `changebot.external-analysis.v1` artifacts or valid
`external-analysis-report.json` summaries whose listed normalized artifacts also
validate. On success it returns bounded JSON and optionally writes it to
`--output`; on failure with `--output`, it writes a `status=error` report before
returning nonzero. Failure reports include stable diagnostic `code`, `field`,
`artifact_role`, optional `path`, `severity`, and `message` fields, enabling
cron/status routing for `artifact_kind_mismatch`, `artifact_path_unavailable`,
`stale_policy_field`, and other validation families without parsing human error
strings. Operators can then tune the generated policy/bounds fields before
running `changebot radar-correlate --config ...`, or write the same shape by
hand:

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

`extraction_candidates_path` points at the fixed extraction-radar
`extraction-candidates.json` artifact. `tigerstyle_findings` lists explicit
repository IDs and their fixed `tigerstyle-findings.json` artifacts; repository
IDs must match the extraction candidate repository references for overlap
matching. `external_analysis` may list already captured
`changebot.external-analysis.v1` artifacts from tools such as Vericoder or the
`external-analysis-report.json` summary emitted by `changebot external-analysis`;
summary paths are expanded to their bounded normalized artifact paths before
validation and correlation. For real captured-tool dogfood, keep the raw
Vericoder trajectory or other tool output as a source artifact. For Vericoder
trajectory records, prefer `changebot external-analysis wrap-vericoder` to create
the normalized envelope and reference it from `source_artifacts` and
`evidence_refs`; for other tools, wrap them in `changebot.external-analysis.v1`,
lint the config with `changebot config lint --kind external-analysis`, and then
inspect `radar-correlation-dashboard.json` fields such as
`external_correlation_count`, `external_counts_by_tool_kind`, and
`external_counts_by_match_reason`, or the detailed `radar-correlation-report.json`
fields `input.external_correlation_count` and
`external_correlations[].match_reasons`. These observations are correlated as
report-only evidence by normalized repository/file spans, selected-text digest,
and source artifact IDs. External observations never add
source mutations, forge comments, branches, or gate authority to the radar
result. The policy weights are additive deterministic score components:
errors, warnings, repeated lint IDs, repeated groups, and cross-repository clone
evidence raise extraction priority, while `high_priority_threshold` determines
which candidates appear as high priority in dashboards. Operators should tune
these weights per rollout profile, then route cron alerts on stable dashboard
counts rather than raw scanner output.

The command writes fixed artifacts only under `--state-dir`:
`radar-correlation-input.json`, `radar-correlation-overlaps.json`,
`radar-correlation-report.json`, `radar-correlation-dashboard.json`,
`radar-correlation-reasoning-requests.json`, and optional
`radar-correlation-reasoning-report.json` when reasoning is explicitly requested.
`radar-correlation-dashboard.json` summarizes source artifact acceptance,
extraction candidates, Tiger Style findings, overlaps, correlated candidates,
high-priority candidates, unmatched findings, top candidate IDs, diagnostics by
reason code, and bounded external-analysis summary fields for cron/operator
routing. Those external fields include observation/correlation counts, distinct
external correlated candidates, top external candidate IDs, counts by tool kind,
and counts by match reason. `radar-correlation-report.json` also
includes bounded `external_correlations` plus input counts for accepted external
analysis observations and candidate links; this evidence is advisory/report-only
and does not affect deterministic gate status unless a future OpenSpec adds an
explicit policy. Missing, stale, malformed,
unsupported, oversized, repository-mismatched, path-mismatched, and span-mismatched
inputs are reported as structured diagnostics instead of being silently ignored or
recovered through ambient source analysis. Correlation artifacts must not include
provider tokens, raw provider payloads, raw scanner payloads, raw stdout/stderr,
environment variables, credentials, or unbounded snippets.

`--hermes-dry-run` and `--hermes-execute` are optional advisory modes over the top
correlated candidates after deterministic ranking. Reasoning requests include only
bounded candidate metadata, score components, overlap reason codes, artifact
references, and an explicit classification schema. Provider failures or malformed
responses preserve `radar-correlation-report.json` and
`radar-correlation-reasoning-requests.json`; they must not change deterministic
ranking, mutate source, publish comments, or alter gate status.

Use `changebot review-fetch` to retrieve Forgejo/Gitea or GitHub review inputs through the
bounded shell before planning a review. It requires `--config`,
`--change-request <id>`, and optionally `--output <review-input.json>`. The
command validates exported config, provider selection, bounds, and request
parameters before resolving the configured token environment variable; then it
fetches change-request metadata, raw diff data, and bounded provider CI/status
summaries. When `--output` is present it also writes a sibling
`inline-anchor-coverage.json` artifact with bounded total, left-side,
right-side, and per-file anchor counts for operator audit. GitHub check runs and Forgejo/Gitea commit statuses become bounded
neutral CI failure observations when their provider states are failed/error; review planning turns them into existing Hermes check-failure
explanation requests or escalation effects according to repair-attempt policy.
Use `changebot review` for bounded review-side shell
integration. The input file
is a serialized `CodeReviewInput` containing a ChangeRequest reference, bounded
diff observation, forge capabilities, review policy, and run bounds. `--dry-run`
returns the pure review plan and extracted Hermes requests without invoking a
reasoning CLI or a forge. `--hermes-dry-run` validates planned review `AskHermes`
requests; `--hermes-execute` runs them through the selected bounded reasoning CLI
client and returns only validated typed responses. `--publish-dry-run` validates neutral
review-comment and review-submission effects through an in-memory forge contract,
including summary-fallback behavior, without resolving credentials or calling a
provider. `review-orchestrate` composes the same stages for cron/service use:
it requires `--config`, `--state-dir`, and exactly one of `--input <json>` or
`--change-request <id>`, writes fixed bounded artifacts under the state
directory including `inline-anchor-coverage.json` and `review-dashboard.json`,
and only runs Hermes or review publication when `--hermes-*` or `--publish-*`
flags are explicitly present. The dashboard artifact joins bounded review,
escalation, anchor-coverage, and optional publication routing counts for audit
without raw provider payloads or secrets. `--publish-execute` requires explicit enabled provider config, validates
that the review repository matches the configured provider repository, then
resolves the token and posts bounded authenticated review comments and summaries.
GitHub comments with neutral inline anchors use the pull-review comment endpoint
with explicit commit id, path, one-based line, and side. Provider diff parsing
records neutral anchors for additions, unchanged context lines, and supported
left-side deletion lines. When a neutral anchor
also carries range-start metadata, GitHub maps `start_line` and `start_side`
into the inline request. Forgejo/Gitea comments with neutral single-line inline
anchors use the pull-review endpoint with explicit commit id, path, body, and
exactly one old or new position; ranged anchors fall back to the issue thread
until a verified ranged provider contract exists. Unanchored comments and
configurations without inline support use the issue-thread or summary fallback
rather than guessing positions; review planning also emits a bounded escalation
reason when requested inline publication cannot be anchored. `review-report.json`
exposes `escalation_note_count`, `escalation_reason_code_counts`, and
`escalation_notes` with bounded reason, stable `reason_code`, finding count,
category, and neutral file/line metadata for operator audit.
`review-publish-report.json` records bounded
`comment_details` for every posted comment with result id, URL, neutral channel
(`inline` or `issue-thread`), and stable `routing_reason_code` for fallback
audit while keeping existing counts and URL arrays. It also records bounded
`routing_reason_code_counts` aggregates for operator dashboards. It fails closed
for missing config, disabled publication, repository mismatch, unsupported
provider patch effects, missing credentials, malformed anchors, or provider
errors.

For scheduled review cron runs across multiple explicit repositories, configure
`schedule.enabled = true`, bounded `max_runs_per_invocation`,
`retention_run_count`, and a list of repository entries with provider config plus
explicit `change_requests` or explicit provider discovery fields. Discovery is
disabled unless a repository sets `discover_open_change_requests = true`, a
positive `discovery_limit`, and optionally `discovery_base_branch`; `--execute`
then fetches one bounded page of open CRs/PRs for that base branch and
deduplicates discovered ids with explicit `change_requests`. A scheduled
repository can set `reasoning = null` to inherit top-level reasoning defaults or
provide a complete `reasoning` override when that repository should use a
separate CLI profile, binary, model/provider/toolsets, or execution caps. Then run:

```bash
changebot review-schedule \
  --config /tmp/changebot-config.json \
  --state-dir /var/lib/changebot/review-schedule \
  --dry-run
```

`review-schedule --dry-run` validates the queue and any discovery bounds,
acquires the local state-dir lock, writes `review-schedule-report.json`,
`review-schedule-rollup.json`, `review-schedule-index.json`, and per-item
planned artifacts, and does not
resolve provider tokens or fetch providers. `--execute` fetches discovered ids for discovery-enabled repositories,
fetches and orchestrates each configured or discovered change request into a
bounded child `runs/` directory, continuing through per-item failures and
recording them in the top level report and rollup. A pre-existing `review-schedule.lock`
fails closed before work starts. The rollup aggregates bounded dashboard counts
from successful child `review-dashboard.json` artifacts and only records paths,
counts, statuses, and stable reason-code totals. `review-schedule-index.json`
points dashboards at the latest schedule report and rollup while retaining only
bounded rollup history. `review-schedule summarize --state-dir <dir>` reads that
index plus the latest rollup and emits bounded JSON by default, or one-line text
with `--format text`; it does not scan `runs/` or read child provider artifacts.
`review-schedule status --state-dir <dir>` reads the same root index and latest
rollup-derived summary data, reports `health=ok|degraded|alert`, and supports
JSON/text output without scanning `runs/`. When setup fails before normal report
artifacts exist but `--state-dir` is known, `review-schedule` best-effort writes
`review-schedule-pre-run-failure.json`; status can surface that bounded alert
artifact instead of requiring cron to parse stderr, with `pre_run_failure_count=1`
and `--fail-on pre_run_failure` support. `--fail-on failed` and comma-separated stable failure-code selectors such as
`--fail-on provider_failure,child_review_failure` make the summary or status command return
nonzero when selected outcomes are present, while still emitting no raw provider
payloads. Every successfully constructed status invocation writes bounded `review-schedule-last-status.json` at the schedule root before fail-on exit enforcement; it records stable fail-on selector names, matched selector names, health, alerting, mode, pre-run failure count, failure-code counts, and source artifact paths for dashboards. When no explicit `--fail-on` is supplied, `review-schedule summarize --config <operator-config.json>` uses schedule-level `summary_fail_on` selectors plus per-repository `summary_fail_on` selectors from `schedule.repositories[]`; explicit CLI selectors override configured defaults. Schedule report, rollup, summary, and last-status artifacts include bounded
`failure_code_counts` using stable codes: `config_error`, `lock_contention`,
`provider_failure`, `child_review_failure`, and `other`; cron notifications
should route on those codes rather than parsing `error` strings. See
`docs/examples/review-schedule-cron.md`,
`docs/examples/review-schedule-systemd.md`, and
`docs/examples/review-schedule-dry-run-config.json` for copyable cron/systemd
sequences, a token-free dry-run sample config, stable artifact paths, and
failure/alert behavior. Retention removes only excess child
directories under `runs/` and records removed paths.

Until concrete Git/forge/check clients are configured, `apply --execute` MUST use an explicit isolated worktree. Direct workspace mutation remains rejected.

## Forgejo/Gitea and GitHub publication

Provider publication is disabled by default and MUST be enabled explicitly in
the exported operator config. Changebot must not infer a forge, repository, or
credential from the ambient checkout.

Minimal Nickel shape for Forgejo/Gitea publication:

```nickel
publication = {
  enabled = true,
  provider = "Forgejo", # or "Gitea"
  forgejo = {
    api_base_url = "https://forge.example",
    owner = "example-owner",
    repository = "example-repo",
    base_branch = "main",
    head_branch = "changebot/update-example",
    token_env = "CHANGEBOT_FORGE_TOKEN",
    max_response_bytes = 16384,
  },
  github = null,
}
```

Minimal Nickel shape for GitHub publication uses the same explicit fields under
`github` and leaves `forgejo` null:

```nickel
publication = {
  enabled = true,
  provider = "GitHub",
  forgejo = null,
  github = {
    api_base_url = "https://api.github.com",
    owner = "example-owner",
    repository = "example-repo",
    base_branch = "main",
    head_branch = "changebot/update-example",
    token_env = "CHANGEBOT_GITHUB_TOKEN",
    max_response_bytes = 16384,
  },
}
```

Runtime flow:

```bash
nickel export config/changebot/default.ncl > /tmp/changebot-config.json
changebot config --input /tmp/changebot-config.json

changebot plan --input plan-input.json --config /tmp/changebot-config.json > /tmp/changebot-plan.json
changebot apply --plan /tmp/changebot-plan.json --dry-run --root <repo>

changebot apply \
  --plan /tmp/changebot-plan.json \
  --execute \
  --root <repo> \
  --isolated-worktree /tmp/changebot-worktrees/<repo>-update \
  --base-ref main \
  --push-remote origin \
  > /tmp/changebot-apply-report.json

changebot publish \
  --execution-report /tmp/changebot-apply-report.json \
  --config /tmp/changebot-config.json \
  --dry-run

changebot publish \
  --execution-report /tmp/changebot-apply-report.json \
  --config /tmp/changebot-config.json \
  --execute
```

The same apply/publish flow can be run with persisted stage artifacts for cron:

```bash
changebot orchestrate \
  --plan-input plan-input.json \
  --config /tmp/changebot-config.json \
  --state-dir /tmp/changebot-runs/<run-id> \
  --root <repo> \
  --execute \
  --isolated-worktree /tmp/changebot-worktrees/<repo>-update \
  --base-ref main \
  --push-remote origin \
  --publish-dry-run
```

Use `--publish-execute` only after the corresponding dry-run artifact has been
inspected. The publish stage reuses the same guarded evidence and provider
pushed-ref readiness gates as `changebot publish`.

Dry-run first is mandatory operator practice. Inspect the JSON execution plan
before `apply --execute`, including preflight status, command count, mutating command
count, deferred effects, and prepared ChangeRequest draft shape. Non-dry-run
execution remains guarded by `--isolated-worktree` and refuses direct workspace
mutation. Add `--push-remote <configured-remote-name>` when provider
publication needs the prepared branch to exist remotely; Changebot does not
infer `origin` or accept credential-bearing remote URLs. After guarded execution,
run `publish --dry-run` first to revalidate provider policy, configured head
branch, pushed-ref evidence, and execution evidence without resolving token
values or calling the provider. Only then run `publish --execute` from the same
saved apply report.

Prepared ChangeRequests may be published only after guarded execution records:

- a successful execution report,
- passing preflight checks,
- bounded changed-file and diff-stat evidence,
- a prepared commit id on the expected branch,
- pushed-ref evidence for provider publication, matching `refs/heads/<branch>`,
- successful required check evidence,
- a prepared ChangeRequest draft linked to that evidence.

If any evidence is missing or failed, publication MUST be blocked before any
provider adapter call.

Secret handling constraints:

- Store tokens only in the named environment variable from `publication.forgejo.token_env`.
- Do not place tokens in Nickel files, JSON config, plan files, execution reports, logs, docs, or ChangeRequest text.
- Treat all provider request summaries as sensitive until redaction has replaced authorization values.
- Rotate the token if it appears outside the environment variable boundary.

## Hermes plugin decision

A Hermes plugin is intentionally deferred. Routine operation MUST use the CLI,
repo-local operator policy, Nickel-exported runtime policy, and Hermes cron
orchestration unless a future proposal documents a concrete UX or integration gap.

Do not require a plugin for scan, plan, apply, report, policy validation, or
isolated execution. If a future plugin is proposed, it should wrap existing
CLI/service behavior and must not move deterministic planning out of
`changebot-core`.

See [`docs/hermes-plugin-decision.md`](hermes-plugin-decision.md) for the
current decision record and revisit criteria.

## Dependency update grouping

Default grouping policy:

- Isolate security updates into their own ChangeRequest or patch series.
- Group routine patch and minor updates by ecosystem and manifest when the batch stays within configured bounds.
- Do not group major updates with routine updates.
- Ask Hermes to assess risk for every major update and every high-risk or unknown-risk update.
- Prefer small, reviewable batches over maximizing throughput.

Bounds:

- Maximum repositories per scheduled run: 16.
- Maximum manifests per repository: 64 for core planning; Cargo discovery may use a higher shell scan cap only when explicitly configured.
- Maximum update candidates per plan: 128.
- Maximum updates per group: 4.
- Maximum queued ChangeRequests per run: 16.
- Maximum repair attempts before escalation: 1 by default.

## Review tone

Human-facing text SHOULD be concise, factual, and evidence-backed.

Use this style:

- State what changed and why it matters.
- Separate deterministic findings from Hermes-assisted reasoning.
- Avoid speculation unless labeled as risk or uncertainty.
- Prefer forge-neutral wording: ChangeRequest, review comment, review summary, patch series.
- Do not mention GitHub-only terms unless a provider-specific adapter is explicitly in use.
- Keep comments actionable and bounded to one issue per comment.

Avoid this style:

- Broad praise or noisy commentary.
- Unbounded lists of low-confidence findings.
- Publishing low-confidence findings as inline comments.
- Claiming checks passed unless changebot has recorded check evidence.

## Verification expectations

Before publishing or recommending a ChangeRequest, changebot should record:

- Manifest paths and lockfile relationship discovered during scan.
- Planned update groups and reasons for isolation or batching.
- Commands requested by policy.
- Check outcomes, including command, exit code, and bounded stdout/stderr context.
- Hermes request purpose, bounded context size, response schema, and validation result when Hermes is used.

Preferred Rust verification commands for this repository:

```bash
nix develop -c cargo fmt --all
nix develop -c cargo test -p changebot-core
nix develop -c cargo test -p changebot-std
nix develop -c cargo test -p changebot
nix develop -c cargo check --workspace --all-targets
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo nextest run --workspace
openspec validate define-hermes-changebot-architecture --json
```

Run `nix flake check -L` before committing implementation slices that affect build, dependencies, CLI behavior, or Nix outputs.

## Escalation rules

Escalate instead of publishing when any of these are true:

- Required checks are absent, fail, or cannot be executed.
- A major, high-risk, or unknown-risk update lacks a valid Hermes risk assessment.
- Hermes returns malformed JSON, missing required fields, overlong fields, or unsupported patch/comment shapes.
- A diff, generated patch, review comment batch, or check log exceeds configured bounds.
- Inline review comments are requested but the forge lacks inline comment capability and summary fallback is disabled.
- A finding confidence is below the publication threshold.
- Repair attempts are exhausted.
- The shell cannot prove which repository, branch, or ChangeRequest an effect targets.

Escalation output should include the repository, affected manifests or files, reason, bounded evidence, and the safest suggested next action.

## ChangeRequest description template

Use this structure when Hermes drafts or rewrites a ChangeRequest description:

```markdown
## Summary

- <one to three bullets describing deterministic changes>

## Risk

- Level: <low|medium|high|unknown>
- Reason: <bounded evidence and Hermes assessment when applicable>

## Verification

- <check command>: <passed|failed|skipped with reason>

## Escalation

- <none, or exact reason human review is required>
```

The shell MUST validate generated descriptions before publication and MUST NOT publish if required sections are missing.

## Suggested Hermes cron prompt

```text
Run changebot for the configured repository using the repo-local operator policy in docs/operator-policy.md. Use changebot CLI JSON output as the source of truth. Keep actions bounded. Do not publish non-dry-run effects unless concrete shell clients and credentials are explicitly configured. Report scanned manifests, planned groups, verification evidence, escalations, and the next safest action.
```
