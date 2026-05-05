# code-review Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: Code Review Workflow [r[code-review.workflow]]
The system MUST support a forge-agnostic code review workflow that analyzes change request diffs, bounded deterministic findings, and bounded CI/check/status failure observations from supported provider adapters; produces bounded review findings/comments/summaries; may request Hermes reasoning for complex diffs and CI failures; and can escalate low-confidence or exhausted-repair cases without publishing unsafe comments.

#### Scenario: Provider check failures produce triage effects [r[code-review.workflow.scenario.provider-check-failures]]
- GIVEN a bounded code review input containing failed check or status observations below the repair attempt limit
- WHEN the review plan is created
- THEN the plan MUST include bounded Hermes CI-failure explanation requests for those failures
- AND the plan MUST reject failures whose log excerpts exceed configured CI log bounds

### Requirement: Review Findings and Comments [r[code-review.findings-comments]]

Review output MUST distinguish deterministic findings, Hermes-assisted findings, human escalation notes, and forge publication effects. Comments MUST reference neutral file paths and line ranges without requiring GitHub-specific review APIs. Inline review comments MUST only be emitted when an observed neutral diff anchor proves the target path, line, side, and commit for an addition, unchanged context line, or supported deletion-side line. Multi-line inline anchors MUST carry explicit start-line and start-side metadata only when the observed diff proves the same-file range. When inline metadata is absent or unsupported and summary fallback is enabled, Changebot MUST avoid fabricating inline positions, MUST produce a bounded summary fallback, and MUST emit bounded escalation evidence explaining that the requested inline comment could not be anchored.

#### Scenario: Finding becomes neutral comment draft [r[code-review.findings-comments.scenario.comment-draft]]

- GIVEN a validated review finding with severity, category, file path, line range, rationale, and suggested remediation
- WHEN publication is allowed by policy and adapter capability
- THEN the core emits a neutral `PostReviewComment` or `SubmitReview` effect description
- AND the shell maps it to the selected forge's review/comment API or to a neutral dry-run publication report

#### Scenario: Low-confidence finding escalates instead of posting [r[code-review.findings-comments.scenario.low-confidence-escalates]]

- GIVEN a review finding below the configured confidence threshold
- WHEN policy disallows low-confidence automated comments
- THEN the plan emits an escalation effect or summary-only review
- AND it does not publish the low-confidence comment directly

#### Scenario: Inline anchor is required for inline comment [r[code-review.findings-comments.scenario.inline-anchor-required]]

- GIVEN a deterministic finding with a file path and line range
- AND the diff observation has no matching inline anchor
- WHEN Changebot plans review effects with inline comments enabled and summary fallback enabled
- THEN the plan MUST not emit a provider inline comment effect for that finding
- AND the plan MUST emit a bounded summary review fallback
- AND the plan MUST emit bounded escalation evidence explaining that the requested inline comment could not be anchored

#### Scenario: Matching inline anchor is attached [r[code-review.findings-comments.scenario.inline-anchor-attached]]

- GIVEN a deterministic finding with a file path and one-based line range
- AND the diff observation contains matching bounded inline anchors for that path and line range, including addition, unchanged context, or supported deletion-side anchors
- WHEN Changebot plans review effects with inline comments enabled
- THEN the emitted review comment MUST include the neutral inline anchor metadata
- AND multi-line comments MUST include explicit range-start metadata only when matching observed start and terminal anchors exist

#### Scenario: Forgejo/Gitea diff anchors are explicit [r[code-review.findings-comments.scenario.forgejo-inline-anchors]]

- GIVEN a Forgejo/Gitea review input fetch has a bounded diff and explicit head commit SHA
- WHEN the shell parses added, unchanged context, or deletion diff lines
- THEN it MUST attach bounded right-side anchors for additions/context and bounded left-side anchors for deletions with head commit id, file path, one-based line, and side metadata
- AND it MUST fail closed when anchor counts exceed configured review comment bounds

### Requirement: Review publication reports SHALL expose comment channel evidence [r[code-review.publication-channel-evidence]]

Review publication reports SHALL include bounded per-comment details that identify whether each posted review comment used a true inline review-comment channel or an issue-thread fallback channel, plus a machine-readable neutral routing reason code for the selected route and bounded aggregate counts for those routing reason codes.

#### Scenario: Inline comment report detail [r[code-review.publication-channel-evidence.scenario.inline-detail]]

- GIVEN a review comment effect with validated inline anchor metadata
- AND the selected provider publishes the comment through a true inline review-comment endpoint
- WHEN Changebot writes the review publication report
- THEN the matching comment detail SHALL report `channel = "inline"`
- AND the matching comment detail SHALL include a stable routing reason code for inline publication
- AND the aggregate routing-code counts SHALL include the inline routing code
- AND the report SHALL include the provider result id and URL
- AND existing posted comment counts and URL lists SHALL remain present

#### Scenario: Fallback comment report detail [r[code-review.publication-channel-evidence.scenario.fallback-detail]]

- GIVEN a review comment effect without usable inline publication metadata or provider inline support
- WHEN Changebot publishes the comment through the issue-thread fallback path
- THEN the matching comment detail SHALL report `channel = "issue-thread"`
- AND the matching comment detail SHALL include a bounded machine-readable routing reason code
- AND the aggregate routing-code counts SHALL include that fallback routing code
- AND the report SHALL include the provider result id and URL

### Requirement: Review fetch inline anchor coverage evidence [r[code-review.review-fetch-inline-anchor-coverage]]

Review fetch and review orchestration MUST persist bounded inline-anchor coverage evidence derived from fetched or supplied `CodeReviewInput` so operators can audit observed inline-anchor availability without scanning raw diffs.

#### Scenario: Review fetch writes coverage artifact [r[code-review.review-fetch-inline-anchor-coverage.scenario.fetch-artifact]]

- GIVEN review-fetch writes a fetched review input artifact
- WHEN the input contains bounded inline anchors
- THEN the command MUST write an inline-anchor coverage artifact with total, left-side, right-side, and per-file counts
- AND the CLI report MUST include the coverage artifact path

#### Scenario: Review orchestration records input coverage [r[code-review.review-fetch-inline-anchor-coverage.scenario.orchestration-artifact]]

- GIVEN review-orchestrate persists `review-input.json`
- WHEN the input has zero or more bounded inline anchors
- THEN it MUST also persist a bounded inline-anchor coverage artifact and include it in orchestration stages

#### Scenario: Coverage is neutral evidence [r[code-review.review-fetch-inline-anchor-coverage.scenario.neutral-evidence]]

- GIVEN provider-specific or saved review input retrieval produced anchors
- WHEN coverage evidence is written
- THEN it MUST expose neutral counts and file paths only
- AND it MUST NOT include provider credentials, raw tokens, or provider-specific position payloads

### Requirement: Review orchestration dashboard artifact [r[code-review.review-dashboard-artifact]]

Review orchestration MUST write a bounded consolidated dashboard artifact that summarizes review, inline-anchor coverage, and optional publication routing evidence without storing provider secrets, raw provider payloads, or provider-specific position data.

#### Scenario: Dashboard joins fixed review artifacts [r[code-review.review-dashboard-artifact.scenario.fixed-artifacts]]

- GIVEN review orchestration has produced review, inline-anchor coverage, and publication reports
- WHEN the orchestration finishes
- THEN it MUST write `review-dashboard.json`
- AND the dashboard MUST include source artifact paths and bounded counts for findings, effects, escalation reason codes, inline-anchor totals, and publication routing reason codes
- AND the orchestration report MUST include the dashboard artifact path

### Requirement: Review report escalation note summary [r[code-review.report-escalation-notes]]

Review report artifacts MUST expose bounded escalation-note summaries derived from review planning effects so operators can audit fallback and escalation reasons without inspecting raw effects. Each note MUST include a bounded machine-readable reason code alongside human-readable reason text, and the report MUST include bounded aggregate counts by reason code for dashboard consumers.

#### Scenario: Unanchored inline fallback note is visible [r[code-review.report-escalation-notes.unanchored-inline]]

- GIVEN review planning emits an escalation because a requested inline comment could not be anchored
- WHEN the CLI writes a review report artifact
- THEN the report MUST include an escalation note with the reason, machine-readable reason code, and bounded finding metadata
- AND the report MUST include aggregate counts keyed by machine-readable reason code
- AND the report MUST NOT include provider secrets or provider-specific position payloads in the note or aggregate counts

#### Scenario: Unknown escalation reason remains bounded [r[code-review.report-escalation-notes.unknown-code]]

- GIVEN review planning emits an escalation reason without a recognized stable code
- WHEN the CLI writes a review report artifact
- THEN the note MUST use a bounded unknown reason code
- AND it MUST preserve the human-readable reason text

#### Scenario: No escalation effects [r[code-review.report-escalation-notes.empty]]

- GIVEN review planning emits no escalation effects
- WHEN the CLI writes a review report artifact
- THEN the report MUST include an empty escalation-note list and zero count

### Requirement: Hermes-Assisted Review [r[code-review.hermes-assisted]]

Hermes-assisted review MUST be represented as bounded `AskHermes` effects with explicit purpose, constrained context, and validated response schema before any comment or patch suggestion is published.

#### Scenario: Hermes reviews complex diff [r[code-review.hermes-assisted.scenario.complex-diff]]

- GIVEN a diff segment within configured context limits and deterministic pre-analysis observations
- WHEN policy requests reasoning-heavy review
- THEN the core emits an `AskHermes` effect for review analysis with an expected schema
- AND the shell validates the Hermes response before converting it into findings or comments

#### Scenario: Suggested patch remains explicit effect data [r[code-review.hermes-assisted.scenario.suggested-patch]]

- GIVEN Hermes proposes a code change for a review finding
- WHEN the response validates against patch policy and allowed file bounds
- THEN the shell records a patch-series observation for the core to plan from
- AND applying or publishing the patch remains an explicit shell effect

### Requirement: CI Failure Triage [r[code-review.ci-failure-triage]]

The system MUST support bounded CI failure triage as a code review workflow that summarizes failing checks, asks Hermes for repair guidance when allowed, and produces comments or patch effects only after schema validation.

#### Scenario: Failing check explanation [r[code-review.ci-failure-triage.scenario.explain-failure]]

- GIVEN a change request with failed checks and bounded logs
- WHEN triage policy allows automated explanation
- THEN the plan includes a review summary or Hermes request explaining likely causes
- AND malformed or over-limit logs are rejected or escalated without publication

#### Scenario: Repair attempt limit [r[code-review.ci-failure-triage.scenario.repair-limit]]

- GIVEN a failing check with a configured maximum number of repair attempts
- WHEN the repair attempt count reaches the bound
- THEN the plan escalates to human review
- AND it does not request another Hermes repair loop

### Requirement: Scheduled Review Iteration [r[code-review.scheduled-review-iteration]]

The system MUST provide a scheduler-friendly review iteration entrypoint that processes an explicit bounded operator-configured list of repositories and change requests, and MAY expand that list from explicitly enabled provider open-change-request discovery without inferring ambient forge state.

#### Scenario: Dry-run validates configured review queue [r[code-review.scheduled-review-iteration.scenario.dry-run]]

- GIVEN scheduled review config with enabled repositories and change-request ids below configured bounds
- WHEN the operator runs review scheduling in dry-run mode
- THEN the system MUST write a top-level schedule report, a bounded rollup artifact, a bounded index artifact, and per-item planned entries without resolving provider tokens or calling providers

#### Scenario: Discovery expands queue only when enabled [r[code-review.scheduled-review-iteration.scenario.discovery-enabled]]

- GIVEN a scheduled repository with open-change-request discovery enabled and bounded by a discovery limit
- WHEN `review-schedule --execute` runs
- THEN the system MUST fetch at most the configured limit of open change request ids for the configured base branch and add them to the bounded schedule queue

#### Scenario: Dry-run does not call providers for discovery [r[code-review.scheduled-review-iteration.scenario.discovery-dry-run-token-free]]

- GIVEN a scheduled repository with discovery enabled
- WHEN `review-schedule --dry-run` runs
- THEN the system MUST validate the discovery config and write planned artifacts without resolving provider tokens or calling provider APIs

#### Scenario: Duplicate discovered ids are deduplicated [r[code-review.scheduled-review-iteration.scenario.discovery-deduplicate]]

- GIVEN the same change request id appears explicitly and through discovery
- WHEN the schedule queue is built
- THEN the system MUST schedule that repository/change-request pair at most once for the invocation

#### Scenario: Lock prevents overlapping scheduled reviews [r[code-review.scheduled-review-iteration.scenario.lock]]

- GIVEN an existing scheduler lockfile in the explicit state directory
- WHEN another scheduled review run starts
- THEN the system MUST fail closed before processing configured entries

#### Scenario: Schedule index points at latest rollup [r[code-review.scheduled-review-iteration.scenario.latest-rollup-index]]

- GIVEN scheduled review writes a schedule report and rollup artifact
- WHEN the schedule iteration completes
- THEN the system MUST write a top-level index artifact with latest schedule report and latest rollup paths
- AND the index MUST include only bounded retained rollup entries
- AND the index MUST NOT include raw diffs, provider payloads, provider positions, or secrets

#### Scenario: Schedule summary reads latest index [r[code-review.scheduled-review-iteration.scenario.summary-latest-index]]

- GIVEN `review-schedule-index.json` points to the latest schedule report and rollup artifact
- WHEN an operator runs `review-schedule summarize --state-dir <dir>`
- THEN the CLI MUST read the index and latest rollup without scanning `runs/`
- AND the output MUST include bounded status, finding, escalation, anchor, comment, reason-code, failure-code, and latest artifact path fields
- AND the output MUST NOT include raw diffs, provider payloads, provider-specific positions, or secrets

#### Scenario: Schedule summary fail-on thresholds [r[code-review.scheduled-review-iteration.scenario.summary-fail-on]]

- GIVEN the latest schedule rollup contains failed runs or matching `failure_code_counts` rows
- WHEN an operator runs `review-schedule summarize --fail-on failed`, `--fail-on <failure_code>`, or `review-schedule summarize --config <config>` with configured schedule/repository fail-on defaults
- THEN the CLI MUST exit nonzero when any selected outcome is present
- AND explicit CLI selectors MUST override configured defaults
- AND the selector set MUST be bounded to `failed`, `config_error`, `lock_contention`, `provider_failure`, `child_review_failure`, and `other`
- AND unsupported selectors MUST fail closed before returning a success summary

#### Scenario: Schedule status reads root artifacts [r[code-review.scheduled-review-iteration.scenario.status-root-artifacts]]

- GIVEN a schedule state directory with `review-schedule-index.json` pointing at the latest rollup artifact
- WHEN an operator runs `review-schedule status --state-dir <dir>`
- THEN the CLI MUST read only the root index and latest rollup-derived summary data
- AND it MUST emit bounded stable JSON by default plus optional one-line text
- AND it MUST report stable health fields derived from failed runs and configured or explicit fail-on threshold selectors
- AND it MUST NOT scan retained child run directories, raw provider payloads, raw diffs, provider positions, tokens, or secrets

#### Scenario: Pre-run failure artifact feeds schedule status [r[code-review.scheduled-review-iteration.scenario.pre-run-failure-status]]

- GIVEN `review-schedule --state-dir <dir>` fails before normal schedule report, rollup, and index artifacts are completed
- WHEN the state directory is known
- THEN the CLI MUST best-effort write bounded `review-schedule-pre-run-failure.json` with stable `failure_code`, `status`, `health`, and bounded error text
- AND `review-schedule status --state-dir <dir>` MUST surface that artifact as `health=alert` when the normal index/rollup summary is unavailable
- AND status output MUST include bounded `pre_run_failure_count` and MUST allow `--fail-on pre_run_failure` to mark setup-failure status as alerting and return nonzero for cron gating
- AND the artifact and status output MUST NOT include raw provider payloads, raw diffs, provider positions, tokens, or secrets

#### Scenario: Schedule rollup aggregates child dashboards [r[code-review.scheduled-review-iteration.scenario.rollup-dashboard-counts]]

- GIVEN scheduled review execution produces one or more child `review-dashboard.json` artifacts
- WHEN the scheduled review run completes
- THEN the system MUST write `review-schedule-rollup.json`
- AND the rollup MUST include bounded totals for run statuses, dashboard count, findings, effects, failure codes, escalation reason codes, inline-anchor coverage, posted comments, and publication routing reason codes
- AND the rollup MUST NOT include raw diffs, provider payloads, provider-specific positions, or credentials

#### Scenario: Schedule failure codes classify failures [r[code-review.scheduled-review-iteration.scenario.failure-codes]]

- GIVEN scheduled review detects config, lock, provider, child review, or unknown failures
- WHEN the schedule report, rollup, or summary is written
- THEN the artifacts MUST include bounded machine-readable failure-code counts
- AND the failure-code values MUST use stable codes `config_error`, `lock_contention`, `provider_failure`, `child_review_failure`, and `other`
- AND cron notifications MUST be able to distinguish those categories without parsing human error text
- AND the artifacts MUST NOT include raw provider payloads, provider-specific positions, diffs, credentials, or token values

#### Scenario: Retention prunes old run directories [r[code-review.scheduled-review-iteration.scenario.retention]]

- GIVEN a configured retention count and old child run directories under the schedule runs directory
- WHEN a scheduled review run completes
- THEN the system MUST remove only excess oldest child run directories and MUST record removed paths in the schedule report

### Requirement: Review schedule last status artifact [r[code-review.scheduled-review-iteration.last-status-artifact]]

The system MUST write a bounded root `review-schedule-last-status.json` artifact for every successfully constructed `review-schedule status` report before fail-on exit enforcement returns a nonzero alert.

#### Scenario: Status sidecar records matched selectors [r[code-review.scheduled-review-iteration.last-status-artifact.scenario.matched-selectors]]

- GIVEN a schedule state directory whose latest root artifacts or pre-run failure sidecar produce a status report
- WHEN an operator runs `review-schedule status --state-dir <dir>` with configured or explicit fail-on selectors
- THEN the CLI MUST write `review-schedule-last-status.json` at the schedule state root
- AND the artifact MUST include bounded stable selector names, matched selector names, status health, alerting state, mode, pre-run failure count, and latest source artifact paths
- AND the artifact MUST be written before returning nonzero for matched fail-on selectors so cron dashboards can explain alerts without parsing stderr
- AND the artifact MUST NOT scan child run directories or include raw provider payloads, raw diffs, provider positions, tokens, or secrets

### Requirement: Extraction radar report [r[code-review.extraction-radar]]

Changebot MUST provide a bounded report-only extraction-radar workflow that detects, normalizes, filters, ranks, and reports duplicate or similar-code clusters across explicitly configured repositories without mutating source trees or publishing forge comments.

#### Scenario: Multi-repository clone clusters become candidates [r[code-review.extraction-radar.multi-repo-candidates]]

- GIVEN an operator config lists repositories below the extraction-radar repository bound
- AND a shell-side scanner adapter emits bounded clone clusters for those repositories
- WHEN extraction radar runs
- THEN Changebot MUST normalize each accepted cluster into core-owned extraction candidates with stable cluster id, repository references, workspace-relative file paths, bounded spans, language, similarity score, duplicated line/token counts, backend provenance, and selected-text digests
- AND it MUST reject or truncate clusters that exceed configured region, snippet, path, repository, or candidate bounds

#### Scenario: Generated and vendor code is excluded [r[code-review.extraction-radar.exclusions]]

- GIVEN scanner output contains generated, vendored, dependency-cache, target/build, snapshot, or explicitly excluded paths
- WHEN extraction radar lowers scanner output
- THEN Changebot MUST exclude those regions before ranking candidates
- AND the report MUST include bounded exclusion counts by machine-readable reason code without copying raw scanner payloads

#### Scenario: Candidates are ranked for extraction value [r[code-review.extraction-radar.ranking]]

- GIVEN normalized extraction candidates remain after filtering
- WHEN Changebot builds the extraction report
- THEN it MUST rank candidates deterministically using bounded evidence such as repository spread, duplicated size, similarity score, language, path role, churn hint when available, and plausible shared-boundary suitability
- AND ties MUST be resolved stably without depending on filesystem enumeration order

#### Scenario: Report artifacts are fixed and bounded [r[code-review.extraction-radar.artifacts]]

- GIVEN an extraction-radar run has accepted scanner observations
- WHEN the run completes
- THEN Changebot MUST write fixed artifacts for radar input, normalized candidates, final extraction report, and dashboard summary under the explicit state directory
- AND those artifacts MUST include schema versions and source artifact paths
- AND they MUST NOT include provider tokens, raw provider payloads, unbounded raw snippets, ambient absolute paths, or secrets

#### Scenario: No mutation during radar [r[code-review.extraction-radar.no-mutation]]

- GIVEN extraction radar scans one or more local repositories
- WHEN the run completes successfully or with a structured scanner/reasoning error
- THEN Changebot MUST NOT modify scanned repository source files, create branches, apply rewrites, or write helper/proof artifacts into scanned repositories
- AND tests MUST prove this no-mutation behavior with fixture repositories

#### Scenario: Vericoder radar concepts are imported safely [r[code-review.extraction-radar.vericoder-reference]]

- GIVEN implementation reuses ideas or code from `../vericoder-mvp`
- WHEN that code is adapted for Changebot
- THEN the reused surface MUST be limited to boundary-safe concepts such as normalized spans, selected-text digests, backend provenance, no-mutation planning evidence, and artifact validation
- AND Changebot core MUST keep owned models and MUST NOT depend on Vericoder runtime crates unless a later shared-crate OpenSpec proves the boundary

### Requirement: Extraction radar dashboard [r[code-review.extraction-radar-dashboard]]

Extraction radar MUST emit a compact dashboard artifact for cron and operator consumers that summarizes candidate and exclusion evidence without requiring dashboards to parse raw scanner output.

#### Scenario: Dashboard summarizes extraction candidates [r[code-review.extraction-radar-dashboard.summary]]

- GIVEN extraction radar writes a final report
- WHEN it writes `extraction-dashboard.json`
- THEN the dashboard MUST include candidate count, high-confidence extraction count, repository count, language counts, excluded cluster counts by reason, top candidate ids, and source artifact paths
- AND it MUST remain bounded by configured dashboard item limits

#### Scenario: Empty scan remains actionable [r[code-review.extraction-radar-dashboard.empty]]

- GIVEN scanner observations contain no accepted duplicate or similar-code clusters after filtering
- WHEN extraction radar writes report artifacts
- THEN the dashboard MUST record zero accepted candidates, exclusion counts when available, scanner backend provenance, and a non-alert healthy status

### Requirement: Tiger Style quality radar [r[code-review.tigerstyle-quality-radar]]

Changebot MUST support a report-only Tiger Style quality radar workflow that analyzes explicitly configured repositories or fixture inputs, normalizes Tiger Style findings into bounded forge-neutral reports, and writes operator-safe artifacts without mutating source files or publishing comments in the first slice.

#### Scenario: Report-only radar writes artifacts [r[code-review.tigerstyle-quality-radar.scenario.report-artifacts]]

- GIVEN an explicit repository root, output directory, rollout profile, and Tiger Style input backend
- WHEN the operator runs Tiger Style quality radar
- THEN Changebot MUST write bounded `tigerstyle-radar-input.json`, `tigerstyle-findings.json`, `tigerstyle-report.json`, and `tigerstyle-dashboard.json` artifacts
- AND the report MUST include stable counts by lint, group, severity, crate, file, fixability, run status, and rollout profile
- AND the dashboard MUST NOT include raw stdout, raw stderr, provider payloads, environment variables, credentials, or unbounded source snippets

#### Scenario: No source mutation [r[code-review.tigerstyle-quality-radar.scenario.no-mutation]]

- GIVEN a repository with Tiger Style findings
- WHEN quality radar runs in its first report-only mode
- THEN Changebot MUST NOT apply cargo fixes, edit source files, create suppressions, publish forge comments, or mutate repository state
- AND all writes MUST be limited to the explicit output/state directory

#### Scenario: Rollout profile is explicit [r[code-review.tigerstyle-quality-radar.scenario.rollout-profile]]

- GIVEN an operator selects `smoke`, `boundary-first`, `inventory-only`, or `hard-gate` policy
- WHEN findings are summarized
- THEN the report MUST record the selected profile and threshold policy
- AND any alert/gate status MUST be derived from explicit configured thresholds rather than implicit tool defaults
- AND unsupported profile names MUST fail closed before tool execution when they affect command scope or gating behavior

#### Scenario: Finding normalization is bounded [r[code-review.tigerstyle-quality-radar.scenario.finding-normalization]]

- GIVEN Tiger Style NDJSON rows with lint, group, severity, file, line, column, message, suggestion, applicability, principle, and crate metadata
- WHEN the shell adapter lowers rows into Changebot observations
- THEN every accepted row MUST have workspace-relative bounded paths, bounded text fields, stable severity/fixability values, and bounded optional suggestion text
- AND rows with malformed JSON, unsupported versions, impossible locations, or over-limit fields MUST be rejected or reported as structured adapter failures

#### Scenario: Future extraction join uses quality evidence [r[code-review.tigerstyle-quality-radar.scenario.extraction-join-seam]]

- GIVEN extraction radar and Tiger Style quality radar have both produced bounded dashboard artifacts for configured repositories
- WHEN a future join workflow ranks extraction candidates
- THEN it MAY use repeated Tiger Style findings on duplicated code as ranking evidence
- AND this quality radar workflow MUST remain useful without requiring extraction radar to run

### Requirement: Radar correlation prioritization [r[code-review.radar-correlation]]

Changebot MUST provide a bounded report-only radar-correlation workflow that consumes previously generated extraction-radar and Tiger Style quality-radar artifacts, correlates duplicate/similar-code candidates with repeated quality findings, and emits prioritized extraction evidence without mutating source repositories or publishing forge comments.

#### Scenario: Correlated quality findings raise extraction priority [r[code-review.radar-correlation.scenario.priority-evidence]]

- GIVEN extraction-radar artifacts contain accepted duplicate or similar-code candidates
- AND Tiger Style quality-radar artifacts contain bounded findings for the same configured repositories
- WHEN radar correlation runs
- THEN Changebot MUST compute bounded overlap evidence between extraction candidate regions and Tiger Style finding locations using repository reference, workspace-relative path, and line-span intersection
- AND the prioritized report MUST expose deterministic score components for extraction evidence, quality evidence, repeated lint/group/severity evidence, and final rank
- AND ties MUST be resolved stably without depending on filesystem enumeration order

#### Scenario: Missing or stale source artifacts are structured [r[code-review.radar-correlation.scenario.artifact-diagnostics]]

- GIVEN one or more configured extraction or Tiger Style source artifacts are missing, stale, malformed, unsupported, or over the configured artifact bound
- WHEN radar correlation validates inputs
- THEN Changebot MUST return or report structured machine-readable diagnostics for each rejected source artifact
- AND it MUST NOT silently re-run scanners, infer ambient repository state, or fall back to raw source analysis

#### Scenario: Fixed report artifacts are operator-safe [r[code-review.radar-correlation.scenario.fixed-artifacts]]

- GIVEN radar correlation completes with zero or more accepted overlaps and optional external-analysis correlations
- WHEN the run writes outputs
- THEN Changebot MUST write `radar-correlation-input.json`, `radar-correlation-overlaps.json`, `radar-correlation-report.json`, and `radar-correlation-dashboard.json` under the explicit state directory
- AND those artifacts MUST include schema versions, source artifact paths, candidate counts, correlated candidate counts, unmatched finding counts, top candidate ids, and bounded counts by lint, group, severity, repository, reason code, external tool kind, and external match reason
- AND they MUST NOT include provider tokens, raw provider payloads, raw scanner payloads, raw stdout, raw stderr, unbounded source snippets, environment variables, ambient absolute paths, or secrets

#### Scenario: Empty correlation remains useful [r[code-review.radar-correlation.scenario.empty-correlation]]

- GIVEN source radar artifacts are valid but no Tiger Style findings overlap extraction candidate regions
- WHEN radar correlation writes report artifacts
- THEN the dashboard MUST record zero correlated candidates, accepted source artifact counts, unmatched finding counts when available, and a non-alert status unless explicit policy thresholds say otherwise
- AND extraction radar and Tiger Style radar MUST remain independently useful without requiring correlation to run

### Requirement: Radar correlation dashboard [r[code-review.radar-correlation-dashboard]]

Radar correlation MUST emit a compact dashboard artifact for cron and operator consumers that summarizes quality-weighted extraction priority and report-only external-analysis evidence without requiring dashboards to parse raw source radar artifacts or detailed correlation arrays.

#### Scenario: Dashboard summarizes joined radar evidence [r[code-review.radar-correlation-dashboard.scenario.summary]]

- GIVEN radar correlation writes a final report
- WHEN it writes `radar-correlation-dashboard.json`
- THEN the dashboard MUST include bounded totals for source artifacts, extraction candidates, Tiger Style findings, overlaps, correlated candidates, high-priority candidates, unmatched findings, diagnostics by reason code, and top candidate ids
- AND it MUST include bounded external-analysis observation count, external correlation count, external correlated candidate count, external top candidate ids, counts by external tool kind, and counts by external match reason
- AND it MUST remain bounded by configured dashboard item limits

#### Scenario: Dashboard remains safe without external evidence [r[code-review.radar-correlation-dashboard.scenario.no-external-evidence]]

- GIVEN radar correlation runs without configured external-analysis artifacts
- WHEN it writes `radar-correlation-dashboard.json`
- THEN external-analysis dashboard summary fields MUST be present as zero counts and empty bounded lists
- AND the dashboard MUST NOT infer ambient external tool state or execute external tools

### Requirement: Post-run review hook [r[code-review.post-run-review-hook]]

Changebot MUST provide a bounded post-run review summary for operator stints that records whether code, specs, docs, policy, or skills changed; what verification ran; whether commits and pushes occurred; whether the worktree is clean; and the single next action recommended for the operator.

#### Scenario: No-op run is explicit [r[code-review.post-run-review-hook.scenario.no-op-explicit]]

- GIVEN an operator stint finishes without code, spec, doc, policy, skill, or artifact improvements
- WHEN Changebot writes the post-run review
- THEN the summary MUST mark the run as a no-op with a bounded reason code and supporting receipts
- AND it MUST either identify the blocker that prevented useful work or recommend exactly one next action to remove the blocker

#### Scenario: Delegated work is independently verified [r[code-review.post-run-review-hook.scenario.delegation-verified]]

- GIVEN a delegated worker reports that it changed files, ran tests, committed, pushed, or published artifacts
- WHEN the parent stint writes post-run review
- THEN Changebot MUST mark the delegated work successful only after parent-side verification confirms the declared file paths, diffs, test receipts, commit hashes, pushed refs, or artifact handles
- AND unverified delegated claims MUST remain pending or failed with a machine-readable reason code

#### Scenario: Turn-end status is concise and complete [r[code-review.post-run-review-hook.scenario.concise-status]]

- GIVEN a stint has completed, checkpointed, or failed
- WHEN Changebot emits a human-readable status summary
- THEN the summary MUST include what changed, what was verified, current dirty state, commit/push status, and exactly one recommended next step with a short reason
- AND it MUST be derived from structured receipts rather than unbounded prose logs
